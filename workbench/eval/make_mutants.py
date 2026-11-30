"""Generate claim-level mutants from the 141 scored upstream claims.

Every mutation is anchored to an exact numeric-token occurrence, not a substring.
The Rust harness scores the same mutated-token occurrence.
"""
import csv
import json
import os
import re

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
PKG = os.path.join(ROOT, 'report(1)', 'report')
SHEET = os.path.join(ROOT, 'workbench', 'eval', 'upstream-full-sheet.csv')
OUT = os.path.join(ROOT, 'workbench', 'eval', 'mutants.json')

rows = list(csv.DictReader(open(SHEET, encoding='utf-8')))
assert len(rows) == 141, len(rows)


def inference_for(task_id):
    path = os.path.join(PKG, 'briefs', f'{task_id}.brief.md')
    out, active = [], False
    for line in open(path, encoding='utf-8').read().splitlines():
        if line.startswith('## '):
            active = '推断' in line or 'INFERENCE' in line
            continue
        if active and line.strip():
            out.append(line)
    return '\n'.join(out)


def sentence_span(text, pos):
    boundaries = '。；;，,\n'
    start = max(text.rfind(c, 0, pos) for c in boundaries) + 1
    ends = [text.find(c, pos) for c in boundaries if text.find(c, pos) != -1]
    end = min(ends) if ends else len(text)
    return start, end + 1 if end < len(text) else end


def token_pattern(raw):
    return re.compile(r'(?<![\d.])' + re.escape(raw) + r'(?![\d.])')


def occurrence_of(text, raw, wanted):
    matches = list(token_pattern(raw).finditer(text))
    if wanted >= len(matches):
        return None
    return matches[wanted].start(), matches[wanted].end()


texts = {}
seen = {}
mutants = []
skips = []
for row in rows:
    task_id = row['task_id']
    raw = row['claim_raw']
    text = texts.setdefault(task_id, inference_for(task_id))
    key = (task_id, raw)
    occurrence = seen.get(key, 0)
    seen[key] = occurrence + 1
    span = occurrence_of(text, raw, occurrence)
    if span is None:
        skips.append((task_id, raw, f'exact token occurrence {occurrence} not found'))
        continue
    pos, token_end = span
    start, end = sentence_span(text, pos)
    sentence = text[start:end]
    is_pct = token_end < len(text) and text[token_end] == '%'
    sign = '-' if raw.startswith('-') else ('+' if raw.startswith('+') else '')
    number = raw.lstrip('+-').replace(',', '')
    try:
        value = float(number)
    except ValueError:
        skips.append((task_id, raw, 'value not parseable'))
        continue
    decimals = len(number.split('.')[1]) if '.' in number else 0

    def add(kind, mutated_raw, mutated_sentence):
        mutated_text = text[:start] + mutated_sentence + text[end:]
        mutated_occurrence = occurrence_of(mutated_text, mutated_raw, 0)
        if mutated_occurrence is None:
            skips.append((task_id, raw, f'mutated token {mutated_raw} not found'))
            return
        # Count earlier equal tokens so the Rust harness selects the same span.
        wanted = len(list(token_pattern(mutated_raw).finditer(mutated_text, 0, mutated_occurrence[0])))
        mutants.append({
            'task_id': task_id,
            'original_raw': raw,
            'mutated_raw': mutated_raw,
            'class': kind,
            'mutated_occurrence': wanted,
            'inference': mutated_text,
        })

    new_value = value + 2.0 if is_pct else value * 1.03
    new_number = f'{new_value:.{decimals}f}'
    add('value', sign + new_number, sentence[:pos - start] + sign + new_number + sentence[token_end - start:])

    if 'Q3' in sentence:
        add('period', raw, sentence.replace('Q3', 'Q2', 1))
    else:
        skips.append((task_id, raw, 'no Q3 cue in sentence'))

    if '合并' in sentence:
        add('scope', raw, sentence.replace('合并', '母公司', 1))
    elif '归母' in sentence:
        add('scope', raw, sentence.replace('归母', '合并', 1))
    else:
        skips.append((task_id, raw, 'no scope cue in sentence'))

    if '万元' in sentence:
        add('unit_scale', raw, sentence.replace('万元', '亿元', 1))
    elif '亿元' in sentence:
        add('unit_scale', raw, sentence.replace('亿元', '万元', 1))
    else:
        skips.append((task_id, raw, 'no unit cue in sentence'))

    flipped = number if raw.startswith('-') else '-' + number
    add('sign', flipped, sentence[:pos - start] + flipped + sentence[token_end - start:])

with open(OUT, 'w', encoding='utf-8') as f:
    json.dump(mutants, f, ensure_ascii=False, indent=2)
print('wrote', len(mutants), 'mutants from', len(rows), 'claims; skips', len(skips))
for cls in sorted({m['class'] for m in mutants}):
    print(' ', cls, sum(1 for m in mutants if m['class'] == cls))
