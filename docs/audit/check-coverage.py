"""Print audit tasks whose output files are missing. Usage: python3 docs/audit/check-coverage.py"""
import csv, os, sys
root = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
rows = list(csv.DictReader(open(os.path.join(root, 'docs/audit/tasks.csv'))))
missing = [r['task_id'] for r in rows if not all(os.path.exists(os.path.join(root, o)) for o in r['outputs'].split(';'))]
print(f"tasks {len(rows)} done {len(rows)-len(missing)} missing {len(missing)}")
if missing: print(' '.join(missing))
