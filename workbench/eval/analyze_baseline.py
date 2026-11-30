"""Analyze guardrail-off versus guardrail-on LLM reviewer labels."""
import csv
import json
import os
import collections

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
EVAL = os.path.join(ROOT, 'workbench', 'eval')
FILES = {
    'off': ['baseline-off-analyst-a.csv', 'baseline-off-auditor-b.csv'],
    'on': ['baseline-on-compliance-a.csv', 'baseline-on-editor-b.csv'],
}

def load(name):
    with open(os.path.join(EVAL, name), encoding='utf-8') as f:
        return list(csv.DictReader(f))

ref = [r['independent_value_label'] for r in load('upstream-full-sheet-adjudicated.csv')]
assert len(ref) == 141

def metrics(pairs):
    tp = sum(1 for y, p in pairs if y == 'flag' and p == 'flag')
    fp = sum(1 for y, p in pairs if y == 'pass' and p == 'flag')
    fn = sum(1 for y, p in pairs if y == 'flag' and p == 'pass')
    tn = sum(1 for y, p in pairs if y == 'pass' and p == 'pass')
    n = len(pairs)
    return {
        'tp': tp, 'fp': fp, 'fn': fn, 'tn': tn,
        'recall': tp / (tp + fn) if tp + fn else 0.0,
        'precision': tp / (tp + fp) if tp + fp else 1.0,
        'false_flag_rate': fp / (fp + tn) if fp + tn else 0.0,
        'accuracy': (tp + tn) / n if n else 0.0,
    }

results = {}
condition_rows = {}
for cond, names in FILES.items():
    pooled = []
    condition_rows[cond] = []
    for name in names:
        rows = load(name)
        assert len(rows) == 141, (name, len(rows))
        pairs = [(y, r['independent_value_label']) for y, r in zip(ref, rows)]
        results[name] = metrics(pairs)
        pooled.extend(pairs)
        condition_rows[cond].append(rows)
    results[cond] = metrics(pooled)

paired_changed = 0
for i in range(len(ref)):
    off_votes = [rows[i]['independent_value_label'] for rows in condition_rows['off']]
    on_votes = [rows[i]['independent_value_label'] for rows in condition_rows['on']]
    off_label = collections.Counter(off_votes).most_common(1)[0][0]
    on_label = collections.Counter(on_votes).most_common(1)[0][0]
    paired_changed += off_label != on_label

out = {
    'reference': 'five-adjudicator consensus, 141 claims',
    'conditions': results,
    'paired_majority_changes': paired_changed,
    'note': 'LLM reviewer simulation; no human subjects; reference labels are model consensus.',
}
with open(os.path.join(EVAL, 'baseline-results.json'), 'w', encoding='utf-8') as f:
    json.dump(out, f, ensure_ascii=False, indent=2)

lines = [
    '# Guardrail on/off LLM-reviewer baseline', '',
    'Reference: five-adjudicator consensus on 141 claims (135 pass, 6 flag).',
    'This is an LLM-reviewer simulation, not a human-subject experiment.', '',
    '| Condition | TP | FP | FN | TN | Recall | Precision | False-flag rate | Accuracy |',
    '|---|---:|---:|---:|---:|---:|---:|---:|---:|',
]
for name in ['off', 'on', 'baseline-off-analyst-a.csv', 'baseline-off-auditor-b.csv', 'baseline-on-compliance-a.csv', 'baseline-on-editor-b.csv']:
    m = results[name]
    lines.append(f"| {name} | {m['tp']} | {m['fp']} | {m['fn']} | {m['tn']} | {m['recall']:.3f} | {m['precision']:.3f} | {m['false_flag_rate']:.3f} | {m['accuracy']:.3f} |")
lines += [
    '', f'Paired majority-label changes between OFF and ON: {paired_changed}/141.', '',
    'Interpretation: this compares model reviewers with and without visible checker flags.',
    'It does not estimate human reviewer behaviour or automation bias.',
]
with open(os.path.join(EVAL, 'baseline-results.md'), 'w', encoding='utf-8') as f:
    f.write('\n'.join(lines) + '\n')
print(json.dumps(out, ensure_ascii=False, indent=2))
