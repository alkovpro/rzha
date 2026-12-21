"""Differential tests for mapping calls and unpacking loop headers from Django 5.2.15."""
import argparse
import ast
from collections import Counter
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

import django

ROOT = Path(django.__file__).parent
REPO = Path(__file__).resolve().parents[1]
VIEWS = {"items", "values", "keys"}


def simple(arg):
    if isinstance(arg, ast.Name):
        return True
    try:
        value = ast.literal_eval(arg)
    except (ValueError, TypeError):
        return False
    return isinstance(value, (str, int, bool, type(None))) or value in ([], {}, ())


def inventory():
    prior = set()
    for filename in ("django-type-sites.md", "django-collection-sites.md"):
        prior.update(re.findall(r"^\d+\. `django/([^`]+)`", (REPO/"docs"/filename).read_text(), re.M))
    rows = []
    for path in sorted(ROOT.rglob("*.py")):
        text = path.read_text()
        for node in ast.walk(ast.parse(text)):
            loc = f"{path.relative_to(ROOT)}:{node.lineno}:{node.col_offset+1}" if hasattr(node,"lineno") else ""
            if loc in prior:
                continue
            if isinstance(node,ast.For) and isinstance(node.target,ast.Tuple) and all(isinstance(t,ast.Name) for t in node.target.elts):
                it=node.iter
                if isinstance(it,ast.Call) and isinstance(it.func,ast.Name) and not it.keywords:
                    op=it.func.id
                    enum_ok=op=="enumerate" and len(node.target.elts)==2 and len(it.args) in (1,2) and isinstance(it.args[0],ast.Name) and (len(it.args)==1 or isinstance(it.args[1],ast.Constant) and isinstance(it.args[1].value,int))
                    zip_ok=op=="zip" and len(it.args)==len(node.target.elts) and all(isinstance(a,ast.Name) for a in it.args)
                    if enum_ok or zip_ok:
                        expr=f"for {ast.get_source_segment(text,node.target)} in {ast.get_source_segment(text,it)}:"
                        rows.append((loc,op,expr,node))
                        continue
            if isinstance(node, ast.For) and isinstance(node.target, ast.Tuple) and isinstance(node.iter, ast.Name):
                if not all(isinstance(t,ast.Name) for t in node.target.elts):
                    continue
                target = ast.get_source_segment(text,node.target)
                expr = f"for {target} in {node.iter.id}:"
                rows.append((loc, "unpack", expr, node))
                continue
            if not isinstance(node, ast.Call) or node.keywords or not isinstance(node.func,ast.Attribute) or not isinstance(node.func.value,ast.Name):
                continue
            op, recv = node.func.attr, node.func.value.id
            if recv in {"self", "copy", "shutil", "hasher", "h", "qs", "queryset", "imports", "skips", "unique_foreign_fields", "related_models", "references"}:
                continue
            if op=="pop" and recv in {"app_labels","context","intervals","remaining","remaining_bits","children","unhandled_params"}:
                continue
            if op in {"update","copy","clear"} and recv not in {"attrs","params","kwargs","defaults","extra_context","annotations","extra_params","messages"}:
                continue
            if op in VIEWS | {"copy","clear"}:
                if node.args: continue
            elif op in {"setdefault","pop"}:
                if len(node.args)>2 or not all(simple(a) for a in node.args): continue
                if not node.args and op=="setdefault": continue
                if node.args and not isinstance(node.args[0],(ast.Name,ast.Constant)): continue
            elif op=="update":
                if len(node.args)!=1 or not isinstance(node.args[0],ast.Name): continue
            else:
                continue
            if any(isinstance(a,ast.Name) and a.id==recv for a in node.args):
                continue
            expr = ast.get_source_segment(text,node)
            rows.append((loc,op,expr,node))
    rows.sort(key=lambda r:(r[1] in {"clear","copy","update"},r[0]))
    assert len(rows)>=500,len(rows)
    return rows[:500]


def build_case(index, row):
    loc,op,expr,node=row
    fn=f"site_{index}"
    if op in {"unpack","enumerate","zip"}:
        fields=[n.id for n in node.target.elts]
        seqs=[node.iter.id] if op=="unpack" else list(dict.fromkeys(a.id for a in node.iter.args if isinstance(a,ast.Name)))
        receiver=", ".join(seqs)
        var="collected_rows"
        while var in fields+seqs:
            var+="_"
        definition=f"def {fn}({receiver}):\n    {var}=[]\n    {expr}\n        {var}.append(({','.join(fields)},))\n    return {var}"
        sample=[tuple(range(len(fields))),tuple(reversed(range(len(fields))))]
        if op=="unpack":
            args=repr(sample)
        else:
            args=", ".join(repr(list(range(i,i+3+i))) for i in range(len(seqs)))
        empty=", ".join("[]" for _ in seqs)
        return definition,[f"print({fn}({args}))",f"print({fn}({empty}))"]
    recv=node.func.value.id
    names=list(dict.fromkeys([recv]+[a.id for a in node.args if isinstance(a,ast.Name)]))
    definition=f"def {fn}({', '.join(names)}):\n    return ({expr})"
    checks=[]
    for variant in range(2):
        values={n:"alpha" if variant==0 else "absent" for n in names}
        if op=="pop" and not node.args:
            values[recv]=["a",None,"b"]
        else:
            mapping={"a":1,"b":False}
            if op in {"pop","setdefault"}:
                key=node.args[0]
                key=values[key.id] if isinstance(key,ast.Name) else key.value
                if key is not None and not isinstance(key,str):
                    if op=="pop" and isinstance(key,int):
                        values[recv]=list(range(max(2,abs(key)+1)))
                    else:
                        raise ValueError((loc,expr,key))
                elif variant==0 or (op=="pop" and len(node.args)==1):
                    mapping[key]=None
            if op=="update":
                values[node.args[0].id]={"a":17,"new":None} if variant else {}
            if not isinstance(values[recv],list):
                values[recv]=mapping if variant==0 or op in {"pop","setdefault"} else {}
        for n,v in values.items():
            checks.append(f"arg_{n}={v!r}")
        checks.append(f"result={fn}({', '.join('arg_'+n for n in names)})")
        checks.append("print(list(result))" if op in VIEWS else "print(result)")
        checks.append(f"print(arg_{recv})")
    return definition,checks


def run(args):
    assert django.get_version()=="5.2.15"
    rows=inventory()
    assert len({r[0] for r in rows})==500
    ledger=["# 500 additional Django mapping and loop sites","",
            "Django 5.2.15. Each entry identifies a tested expression or loop header by file, line and one-based UTF-8 byte column. The harness supplies representative operands and compares outputs and post-call state with CPython.",""]
    output=bytearray()
    with tempfile.TemporaryDirectory() as tmp:
        work=Path(tmp)
        entry,out,binary=work/"entry.py",work/"out",work/"native"
        for start in range(0,500,25):
            program=[]
            for index,row in enumerate(rows[start:start+25],start+1):
                definition,checks=build_case(index,row)
                if args.baseline:
                    entry.write_text(definition+"\n")
                    before=subprocess.run([args.baseline,entry,out],capture_output=True)
                    assert before.returncode==2,(row[:3],before)
                program.extend([definition,*checks])
                loc,op,expr,_=row
                ledger.append(f"{index}. `django/{loc}` ({op}) — `{' '.join(expr.split())}`")
            if start==0:
                text=(ROOT/"contrib/admin/utils.py").read_text()
                helpers=[ast.get_source_segment(text,f) for f in ast.parse(text).body
                         if isinstance(f,ast.FunctionDef) and f.name in {"flatten","flatten_fieldsets"}]
                assert len(helpers)==2
                program.extend(helpers)
                program.extend(["print(flatten_fieldsets([('Contact', {'fields': [('first', 'last'), 'email']})]))",
                                "print(flatten_fieldsets([]))", "d={'a': 0}", "alias=d", "stored=d.items()",
                                "alias['a']=2", "print(list(stored))"])
                program.extend(["class Sample:\n    label='first'", "def namespace(cls):\n    return cls.__dict__.items()",
                                "view=namespace(Sample)", "Sample.extra=5", "print(list(view))",
                                "def change(m):\n    m['a']=42", "m={'a':0}", "view=m.values()", "change(m)",
                                "print(list(view))", "print(view==view)", "print(view==m.values())"])
            entry.write_text("\n".join(program)+"\n")
            expected=subprocess.check_output([sys.executable,entry])
            subprocess.run([REPO/"target/debug/rzha",entry,out,"--python",sys.executable],check=True)
            subprocess.run(["rustc",out/"main.rs","-o",binary],check=True)
            actual=subprocess.check_output([binary])
            assert actual==expected,(start,[(a,b) for a,b in zip(actual.splitlines(),expected.splitlines()) if a!=b][:3])
            output.extend(expected)
            if args.save:
                args.save.mkdir(exist_ok=True,parents=True)
                shutil.copy2(binary,args.save/f"batch-{start:03}")
    if args.save:
        (args.save/"expected").write_bytes(output)
    if args.ledger:
        args.ledger.write_text("\n".join(ledger)+"\n")
    print(Counter(r[1] for r in rows),len({r[0].split(":")[0] for r in rows}),"files")


if __name__=="__main__":
    parser=argparse.ArgumentParser()
    for flag in ["--baseline","--save","--ledger"]:
        parser.add_argument(flag,type=Path)
    run(parser.parse_args())
