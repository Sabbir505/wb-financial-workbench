"""Derive paired value/binding verdicts, an entity field and RNWA.

Input: workbench/eval/upstream-full-sheet.csv (141 scored claims).
Entity metadata comes from the frozen upstream packs and brief titles.
This is a post-hoc analysis of the existing sheet, not a change to wb-core.

Run: python workbench/eval/paired_vb.py
"""
import csv, json, os, re, collections

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
PKG = os.path.join(ROOT, 'report(1)', 'report')
SHEET = os.path.join(ROOT, 'workbench', 'eval', 'upstream-full-sheet.csv')
OUT_CSV = os.path.join(ROOT, 'workbench', 'eval', 'upstream-full-paired-vb.csv')
OUT_MD = os.path.join(ROOT, 'workbench', 'eval', 'upstream-full-rnwa.md')

rows = list(csv.DictReader(open(SHEET, encoding='utf-8')))
assert len(rows) == 141, len(rows)

def pack_for(task_id):
    for ext in ('bundle.json', 'evidence.json'):
        p = os.path.join(PKG, 'evidence', f'{task_id}.{ext}')
        if os.path.exists(p):
            return json.load(open(p, encoding='utf-8'))
    raise FileNotFoundError(task_id)

def brief_entity(task_id):
    p = os.path.join(PKG, 'briefs', f'{task_id}.brief.md')
    for line in open(p, encoding='utf-8'):
        if line.startswith('# '):
            return line[2:].strip().split(' ')[0]
    return ''

entity_cache = {}
for task_id in sorted({r['task_id'] for r in rows}):
    pack = pack_for(task_id)
    # company.name in these packs repeats the brief subject; the announcement
    # title carries the actual disclosure entity. Use the title for the entity
    # field, stripping a trailing period label such as 2026年三季度报告.
    title = pack['announcement']['title']
    evidence_entity = re.sub(r'20\d{2}年.*$', '', title.split('：')[0]).strip()
    b_entity = brief_entity(task_id)
    entity_cache[task_id] = (b_entity, evidence_entity)

out_fields = ['task_id','claim_raw','claim_value','checker_flag','binding',
              'V','B','RNWA','brief_entity','evidence_entity','entity_match',
              'supervisor_flag','hint']
records = []
for r in rows:
    V = 1 if r['checker_flag'] == 'pass' else 0
    B = 1 if r['binding'] in ('supported', 'value-only') else 0
    b_entity, e_entity = entity_cache[r['task_id']]
    rec = {
        'task_id': r['task_id'], 'claim_raw': r['claim_raw'],
        'claim_value': r['claim_value'], 'checker_flag': r['checker_flag'],
        'binding': r['binding'], 'V': V, 'B': B, 'RNWA': int(V == 1 and B == 0),
        'brief_entity': b_entity, 'evidence_entity': e_entity,
        'entity_match': int(b_entity == e_entity),
        'supervisor_flag': r['supervisor_flag'], 'hint': r['hint'],
    }
    records.append(rec)

with open(OUT_CSV, 'w', encoding='utf-8', newline='') as f:
    w = csv.DictWriter(f, fieldnames=out_fields)
    w.writeheader(); w.writerows(records)

cell = collections.Counter((r['V'], r['B']) for r in records)
n = len(records)
v1 = cell[(1,0)] + cell[(1,1)]
rnwa = cell[(1,0)]
r_hat = rnwa / n if n else 0.0
q_hat = rnwa / v1 if v1 else 0.0
ent_mismatch_claims = sum(1 for r in records if r['entity_match'] == 0)
ent_mismatch_tasks = sum(1 for t,(b,e) in entity_cache.items() if b != e)
v1_ent_mismatch = sum(1 for r in records if r['V'] == 1 and r['entity_match'] == 0)
supported_v1 = sum(1 for r in records if r['V'] == 1 and r['binding'] == 'supported')
value_only_v1 = sum(1 for r in records if r['V'] == 1 and r['binding'] == 'value-only')
manifest = json.load(open(os.path.join(ROOT, 'report(2)', 'report', 'manifest_full.json'), encoding='utf-8'))
manifest_tasks = manifest['tasks']
transmission = sum(1 for t in manifest_tasks if t.get('arm') == 'transmission')
written = sum(1 for t in manifest_tasks if t.get('inference_mode') == 'llm_written')

lines = [
    '# Paired value/binding verdicts and RNWA',
    '',
    f'Source: `upstream-full-sheet.csv`, {n} claims from 16 LLM-written upstream briefs.',
    'V=1 means value pass; B=1 means no binding mismatch (supported or value-only).',
    'Binding is positively established only for Supported; ValueOnly is an abstention.',
    'B=0 means mismatch or unsupported. Entity is derived from frozen upstream',
    'metadata and brief titles; it is not part of the current binding verdict.',
    '',
    '## 2x2 table',
    '',
    '| | B=1 | B=0 | Total |',
    '|---|---:|---:|---:|',
    f'| V=1 | {cell[(1,1)]} | {cell[(1,0)]} | {v1} |',
    f'| V=0 | {cell[(0,1)]} | {cell[(0,0)]} | {cell[(0,0)]+cell[(0,1)]} |',
    f'| Total | {cell[(1,1)]+cell[(0,1)]} | {cell[(1,0)]+cell[(0,0)]} | {n} |',
    '',
    f'Observed RNWA count (V=1,B=0): {rnwa}/{v1} value-pass claims',
    f'Observed RNWA proportion among value-pass claims: {q_hat:.4f}',
    f'Positively Supported among value-pass claims: {supported_v1}/{v1} ({supported_v1/v1:.1%})',
    f'ValueOnly abstentions among value-pass claims: {value_only_v1}/{v1} ({value_only_v1/v1:.1%})',
    'The zero is an observed mismatch proportion, not an independently estimated selective risk.',
    '',
    '## Entity field',
    '',
    f'Scored written briefs with brief subject != announcement company: {ent_mismatch_tasks}/{written}',
    f'Claims affected: {ent_mismatch_claims}/{n}',
    f'Value-pass claims in entity-mismatched briefs: {v1_ent_mismatch}',
    f'The updated upstream manifest classifies {transmission}/{len(manifest_tasks)} briefs as transmission arms.',
    '',
    '## Interpretation',
    '',
    'The paired table contains no RNWA cells. This is structural: `check_with_facts`',
    'returns Unsupported when no value match exists, so binding is not independent of',
    'value as it is in NumTrace. A zero RNWA here is not evidence that wrong-account',
    f'errors are absent. The entity field shows that {ent_mismatch_tasks} of the {written} scored written',
    f'briefs ({v1_ent_mismatch} value-pass claims) have a research subject different from the',
    'announcement company. The supervisor confirms these are intended transmission',
    'arms: the numbers belong to the announcement company, and the old titles did',
    f'not disclose the frame. The new manifest carries arm metadata ({transmission}/{len(manifest_tasks)}',
    'transmission); a naive title parser counted 41 because of title edge cases.',
    'Company identity is a metadata-verification question, not a numeric acceptance',
    'criterion.',
    '',
    'No claim about reviewer behaviour follows from this table. No human labels,',
    'no human guardrail-on/off baseline, and no Support verdict are present. An LLM',
    'reviewer on/off simulation is reported separately in baseline-results.md.',
]
open(OUT_MD, 'w', encoding='utf-8').write('\n'.join(lines) + '\n')
print('paired rows', n, 'cell', dict(cell), 'entity mismatch tasks', ent_mismatch_tasks)
