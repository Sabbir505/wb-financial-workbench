import csv, os
root = r'D:\projects\thesis\workbench\eval'
rows = list(csv.DictReader(open(os.path.join(root, 'upstream-full-sheet.csv'), encoding='utf-8')))
off = os.path.join(root, 'baseline-off-blind.csv')
on = os.path.join(root, 'baseline-on-guardrail.csv')
with open(off, 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f)
    w.writerow(['task_id','claim_raw','claim_value','independent_value_label','reason_code','adjudicator','notes'])
    for r in rows:
        w.writerow([r['task_id'], r['claim_raw'], r['claim_value'], '', '', '', ''])
with open(on, 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f)
    w.writerow(['task_id','claim_raw','claim_value','checker_flag','binding','checker_hint','independent_value_label','reason_code','adjudicator','notes'])
    for r in rows:
        w.writerow([r['task_id'], r['claim_raw'], r['claim_value'], r['checker_flag'], r['binding'], r['hint'], '', '', '', ''])
print('wrote', len(rows), 'rows per condition')
