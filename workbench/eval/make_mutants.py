"""Generate subtle claim mutants from the 141 scored upstream claims.

Each mutant changes one property of one claim: value magnitude, period, scope,
unit/scale or sign. The evidence pack is left unchanged. The Rust harness
exp_mutants.rs runs the checker on each mutated inference and records whether
the checker flagged that claim.

Run: python workbench/eval/make_mutants.py
"""
import csv, json, os, re

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
PKG = os.path.join(ROOT, 'report(1)', 'report')
SHEET = os.path.join(ROOT, 'workbench', 'eval', 'upstream-full-sheet.csv')
OUT = os.path.join(ROOT, 'workbench', 'eval', 'mutants.json')

rows = list(csv.DictReader(open(SHEET, encoding='utf-8')))
assert len(rows) == 141, len(rows)

def inference_for(task_id):
    p = os.path.join(PKG, 'briefs', f'{task_id}.brief.md')
    lines = open(p, encoding='utf-8').read().splitlines()
    out, active = [], False
    for line in lines:
        if line.startswith('## '):
            active = '推断' in line or 'INFERENCE' in line
            continue
        if active and line.strip():
            out.append(line)
    return '\n'.join(out)

def sentence_span(text, pos):
    boundaries = '。；;，,\n'
    starts = [text.rfind(c, 0, pos) for c in boundaries]
    start = max(starts) + 1
    ends = [text.find(c, pos) for c in boundaries if text.find(c, pos) != -1]
    end = min(ends) if ends else len(text)
    return start, end + 1 if end < len(text) else end

mutants = []
skips = []
for row in rows:
    task_id = row['task_id']
    raw = row['claim_raw']
    text = inference_for(task_id)
    pos = text.find(raw)
    if pos < 0:
        skips.append((task_id, raw, 'claim token not found in INFERENCE'))
        continue
    s, e = sentence_span(text, pos)
    sentence = text[s:e]
    is_pct = pos + len(raw) < len(text) and text[pos + len(raw)] == '%'
    sign = '-' if raw.startswith('-') else ('+' if raw.startswith('+') else '')
    number = raw.lstrip('+-').replace(',', '')
    try:
        value = float(number)
    except ValueError:
        skips.append((task_id, raw, 'value not parseable'))
        continue
    decimals = len(number.split('.')[1]) if '.' in number else 0

    def make(kind, mutated_raw, mutated_sentence):
        mutated_text = text[:s] + mutated_sentence + text[e:]
        mutants.append({
            'task_id': task_id, 'original_raw': raw, 'mutated_raw': mutated_raw,
            'class': kind, 'expected': 'flag', 'inference': mutated_text,
        })

    # 1. Value magnitude: +3% for amounts, +2 percentage points for percentages.
    new_value = value + 2.0 if is_pct else value * 1.03
    new_number = f'{new_value:.{decimals}f}'
    make('value', sign + new_number, sentence[:pos - s] + sign + new_number + sentence[pos - s + len(raw):])

    # 2. Period: Q3 to Q2 in the same sentence, if such a cue exists.
    if 'Q3' in sentence:
        make('period', raw, sentence.replace('Q3', 'Q2', 1))
    else:
        skips.append((task_id, raw, 'no Q3 cue in sentence'))

    # 3. Scope: swap a scope word in the same sentence, if present.
    if '合并' in sentence:
        make('scope', raw, sentence.replace('合并', '母公司', 1))
    elif '归母' in sentence:
        make('scope', raw, sentence.replace('归母', '合并', 1))
    else:
        skips.append((task_id, raw, 'no scope cue in sentence'))

    # 4. Unit/scale: swap 万元/亿元 in the same sentence, if present.
    if '万元' in sentence:
        make('unit_scale', raw, sentence.replace('万元', '亿元', 1))
    elif '亿元' in sentence:
        make('unit_scale', raw, sentence.replace('亿元', '万元', 1))
    else:
        skips.append((task_id, raw, 'no unit cue in sentence'))

    # 5. Sign: flip a leading sign or add one.
    flipped = number if raw.startswith('-') else '-' + number
    make('sign', flipped, sentence[:pos - s] + flipped + sentence[pos - s + len(raw):])

with open(OUT, 'w', encoding='utf-8') as f:
    json.dump(mutants, f, ensure_ascii=False, indent=2)
print('wrote', len(mutants), 'mutants from', len(rows), 'claims; skips', len(skips))
for cls in sorted({m['class'] for m in mutants}):
    print(' ', cls, sum(1 for m in mutants if m['class'] == cls))
