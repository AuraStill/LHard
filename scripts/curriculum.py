"""Compile the handwritten syllabus. Offline and deterministic, no runtime interpreter."""
from pathlib import Path
import ast, math, re, operator as op
from os import chdir

chdir(Path(__file__).resolve().parents[1])
data = Path("data")
out = data/"generated"
out.mkdir(exist_ok=True)
ops = {ast.Add:op.add,ast.Sub:op.sub,ast.Mult:op.mul,ast.Div:op.truediv,ast.Pow:op.pow,ast.Mod:op.mod}
func = dict(ceil=math.ceil,floor=lambda v:math.floor(round(v,12)),sqrt=math.sqrt,log=math.log,log2=math.log2,exp=math.exp,sin=math.sin,abs=abs,min=min,max=max)
def calculate(s,x,y):
    def run(a):
        if isinstance(a,ast.Constant) and isinstance(a.value,(int,float)):return a.value
        if isinstance(a,ast.Name):return dict(x=x,y=y,pi=math.pi)[a.id]
        if isinstance(a,ast.Call):return func[a.func.id](*(run(e) for e in a.args))
        if isinstance(a,ast.UnaryOp) and isinstance(a.op,ast.USub):return -run(a.operand)
        if isinstance(a,ast.BinOp):return ops[type(a.op)](run(a.left),run(a.right))
        raise ValueError(s)
    value=run(ast.parse(s,mode='eval').body)
    assert math.isfinite(value)
    return value
def fm(n):
    v=round(n,3)
    return f"{v:.3f}".rstrip("0").rstrip(".") if v else '0'
def blocks(name):
    return [b.splitlines() for b in (data/name).read_text().strip().split('\n\n')]
def fmt(s,x='x',y='y'):
    a=re.sub(r'\bx\b',str(x),s)
    a=re.sub(r'\by\b',str(y),a)
    return a.replace('**','^').replace('*',' × ').replace('/',' ÷ ').replace('pi','π').replace('log(','ln(')
old=blocks("course.txt")
bridge=blocks("bridges.txt")
lids=[b[0].split('|')[0] for b in bridge]
prereq=dict(row.split() for row in (data/"prerequisites.txt").read_text().splitlines())
sequence=[]
stage=0
for line in (data/'path.txt').read_text().splitlines():
    if not line.strip():continue
    if line.startswith('#'):
        stage,unit=line[1:].split('|')
        stage=int(stage)
    elif line.startswith('@'):
        key,job=line[1:].split('|')
        assert int(key[:2])==stage
        sequence.append((key,stage,unit,job,None))
    elif line.startswith('+'):
        key=line[1:].split('|')[0]
        sequence.append((key,stage,unit,None,[line[1:]]))
    else:sequence[-1][-1].append(line)
ids=[r[0] for r in sequence]
figures=[line.split('|') for line in (data/'figures.txt').read_text().splitlines()]
inquiries=[line.split('|') for line in (data/"inquiry.txt").read_text().splitlines()]
transfer=[line.split('|') for line in (data/"transfer.txt").read_text().splitlines()]
assert [r[0] for r in transfer]==ids
assert all(len(r)==5 and all(r) and len(r[2].split('>'))==3 and r[2].split('>')[-1]!=r[3] for r in transfer)
assert len({r[1] for r in transfer})==len(ids)
assert [r[0] for r in inquiries]==ids
assert all(len(r)==12 and all(r) and r[4]!=r[5] and r[9]!=r[10] for r in inquiries)
assert [f[0] for f in figures]==ids and all(len(f)==4 for f in figures)
assert len(set(ids))==len(ids) and set(lids)<=set(ids)
assert sorted(s for _,s,*_ in sequence)==[s for _,s,*_ in sequence]
course,links,meta=[],[],[]
stages=[0]*9
last=''
table=['# LHard 0.7 ｜ 课程与作品索引','','按先后顺序学习。每课在「动手验证」中提交一份作品证据。模型数据与实物记录分开标记。没有相应器材或实验室条件时，提交设计图和预测，实测留空。','','[学习方法与工程包说明](README.md)']
for idx,(key,stage,unit,job,lines) in enumerate(sequence):
    stages[stage-1]+=1
    code=f'{stage:02}.{stages[stage-1]:02}'
    if last!=unit:
        table.extend(['',f'## {stage:02} · {unit}','','| 课程 | 实验或结果量 | 需要交付的证据 |','|---|---|---|'])
        last=unit
    prev=ids.index(prereq[key])+1 if key in prereq else idx
    assert 0<=prev<=idx,key
    if lines is None:
        k=lids.index(key)
        lesson=old[k].copy()
        b=bridge[k].copy()
        title,lab=lesson[0].split('|')
        heading=b[0].split('|')[-1]
        b[0]=f'{code}|{prev}|{heading}'

        experiment='-'
        label=dict(re.findall(r'lab!\("([^"]+)","([^"]+)"',Path('src/labs.rs').read_text()))[lab]
    else:
        assert len(lines)==5,(code,lines)
        _,title,flow=lines[0].split('|')
        parts=flow.split('>')
        body=lines[1].split('|')
        assert len(parts)==len(body)==3 and min(map(len,body))>=15,(title,body)
        a,X,c,Y,z,u,formula=lines[2].split('|')
        X=X.split(',');Y=Y.split(',')
        assert len(X)==5 and len(Y)==4,(key,X,Y)
        assert len(lines[3].split('|'))==5,title
        job,teach=lines[4].split('|')
        def value(i,j):return fm(calculate(formula,float(X[i]),float(Y[j])))
        def explain(i,j):
            return f'x = {X[i]}，y = {Y[j]}。代入 {fmt(formula,"("+X[i]+")","("+Y[j]+")")}，得到{z}约 {value(i,j)} {u}。'
        def problem(i,j):
            return f'{title} · 按本课模型，x（{a}）为 {X[i]}，y（{c}）为 {Y[j]}。求{z}。'
        results=[value(i,j) for j in range(3) for i in range(4)]
        assert len(set(results))>=3,(key,results)
        i,j=2,1
        alt=sorted(set(results)-{value(i,j)},key=lambda v:(abs(float(v)-float(value(i,j))),v))
        q='|'.join([problem(i,j),*(f'{v} {u}' for v in [value(i,j),*alt[:2]]),explain(i,j)])
        legend=f'x 表示{a}，y 表示{c}。按标明的单位代入。'
        for token,definition in [('floor','floor 取不大于输入的最大整数。'),('%','% 在公式中表示取余。'),('sqrt','sqrt 表示开平方。'),('exp','exp 表示以自然常数 e 为底的指数。'),('log(','ln 表示自然对数。'),('**','^ 表示乘方。'),('sin(','sin 按弧度求正弦。'),('pi','π 取圆周率。'),('max(','max 取括号中较大的值。')]:
            if token in formula: legend+=definition
        equation=f'{z} ({u}) = {fmt(formula)}'
        task=f'固定 y（{c}），先预测 x（{a}）从 {X[0]} 变为 {X[-2]} 时{z}如何变化。验证后再换一个 y，寻找结论成立的边界。'
        lesson=[title+'|sweep',teach,legend,explain(0,1),equation,explain(1,0),task,lines[3],q,teach]
        b=[f'{code}|{prev}|{title}',*(f'{name}|{txt}' for name,txt in zip(parts,body)),f'{problem(4,3)}最多保留三位小数。|{u}|{value(4,3)}|{explain(4,3)}']
        experiment='|'.join([a,','.join(X[:4]),c,','.join(Y[:3]),z,u,','.join(results)])
        label=z+' / '+u
    meta.append('|'.join([key,str(stage),unit,job,experiment]))
    table.append(f'| {code} {title} | {label} | {job} |')
    course.append('\n'.join(lesson))
    links.append('\n'.join(b))
for name,content in [('lessons','\n\n'.join(course)),('bridges','\n\n'.join(links)),('index','\n'.join(meta))]:
    # Cargo watches these inputs. Keep mtimes stable on an identical rebuild.
    dest = out / (name + '.txt')
    encoded = (content + '\n').encode('utf-8')
    if not dest.is_file() or dest.read_bytes() != encoded:
        dest.write_bytes(encoded)
table.insert(2,f'**{len(meta)} 节独立课程 · {sum(l.startswith("#") for l in (data/"path.txt").read_text().splitlines())} 个单元 · {len(meta)*2} 道选择题 · {len(meta)} 道实算题 · {len(meta)} 个盲测排错情境**\n')
Path('课程总表.md').write_text('\n'.join(table)+'\n')
print('Lessons:',len(meta),stages)
