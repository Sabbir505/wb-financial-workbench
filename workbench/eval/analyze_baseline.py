"""Analyze guardrail-off versus guardrail-on LLM reviewer labels."""
import csv
import json
import os

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
EVAL = os.path.join(ROOT, 'workbench', 'eval')
FILES = {
    'off': ['baseline-off-analyst-a.csv', 'baseline-off-auditor-b.csv'],
    'on': ['baseline-on-compliance-a.csv', 'baseline-on-editor-b.csv'],
}
ADJUDICATORS = [
    'upstream-full-sheet-adjudicated.csv',
    'upstream-full-sheet-adjudicated-auditor.csv',
    'upstream-full-sheet-adjudicated-compliance.csv',
    'upstream-full-sheet-adjudicated-provenance.csv',
    'upstream-full-sheet-adjudicated-bilingual.csv',
]


def load(name):
    with open(os.path.join(EVAL, name), encoding='utf-8') as f:
        return list(csv.DictReader(f))


def row_key(row):
    return (row['task_id'], row['claim_raw'])


base = load('upstream-full-sheet-adjudicated.csv')
assert len(base) == 141
keys = [row_key(r) for r in base]
# Repeated raw values are legitimate; identity is the ordered (task, raw) sequence.

reference_labels = []
for name in ADJUDICATORS:
    rows = load(name)
    assert [row_key(r) for r in rows] == keys, f'row order/key mismatch: {name}'
    labels = [r['independent_value_label'] for r in rows]
    if not reference_labels:
        reference_labels = labels
    else:
        assert labels == reference_labels, f'adjudicator disagreement: {name}'
assert reference_labels.count('pass') == 135
assert reference_labels.count('flag') == 6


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
        assert [row_key(r) for r in rows] == keys, f'row order/key mismatch: {name}'
        pairs = [(y, r['independent_value_label']) for y, r in zip(reference_labels, rows)]
        results[name] = metrics(pairs)
        pooled.extend(pairs)
        condition_rows[cond].append(rows)
    results[cond] = metrics(pooled)

unanimous_off_false = 0
split_off_false = 0
any_off_false = 0
on_removed_union = 0
for i, truth in enumerate(reference_labels):
    off = [rows[i]['independent_value_label'] for rows in condition_rows['off']]
    on = [rows[i]['independent_value_label'] for rows in condition_rows['on']]
    off_flags = sum(v == 'flag' for v in off)
    if truth == 'pass' and off_flags == 2:
        unanimous_off_false += 1
    if truth == 'pass' and off_flags == 1:
        split_off_false += 1
    if truth == 'pass' and off_flags > 0:
        any_off_false += 1
        if all(v == 'pass' for v in on):
            on_removed_union += 1

out = {
    'reference': 'unanimous five-adjudicator labels, 141 claims',
    'conditions': results,
    'paired_claim_accounting': {
        'off_unanimous_false_flags': unanimous_off_false,
        'off_split_false_flags': split_off_false,
        'off_any_false_flag_union': any_off_false,
        'on_removed_off_false_flag_union': on_removed_union,
    },
    'note': 'LLM reviewer simulation; no human subjects; reference labels are model consensus.',
}
with open(os.path.join(EVAL, 'baseline-results.json'), 'w', encoding='utf-8') as f:
    json.dump(out, f, ensure_ascii=False, indent=2)

lines = [
    '# Guardrail on/off LLM-reviewer baseline', '',
    'Reference: unanimous five-adjudicator labels on 141 claims (135 pass, 6 flag).',
    'This is an LLM-reviewer simulation, not a human-subject experiment.', '',
    '| Condition | TP | FP | FN | TN | Recall | Precision | False-flag rate | Accuracy |',
    '|---|---:|---:|---:|---:|---:|---:|---:|---:|',
]
for name in ['off', 'on', 'baseline-off-analyst-a.csv', 'baseline-off-auditor-b.csv',
             'baseline-on-compliance-a.csv', 'baseline-on-editor-b.csv']:
    m = results[name]
    lines.append(
        f"| {name} | {m['tp']} | {m['fp']} | {m['fn']} | {m['tn']} | "
        f"{m['recall']:.3f} | {m['precision']:.3f} | {m['false_flag_rate']:.3f} | {m['accuracy']:.3f} |"
    )
lines += [
    '',
    f'OFF false-flag accounting: {unanimous_off_false} unanimous, '
    f'{split_off_false} split-vote, {any_off_false} in the any-reviewer union.',
    f'ON reviewers removed all {on_removed_union} claims in the OFF false-flag union.', '',
    'Interpretation: this compares model reviewers with and without visible checker flags.',
    'It does not estimate human reviewer behaviour or automation bias.',
]
with open(os.path.join(EVAL, 'baseline-results.md'), 'w', encoding='utf-8') as f:
    f.write('\n'.join(lines) + '\n')
print(json.dumps(out, ensure_ascii=False, indent=2))
