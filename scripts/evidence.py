"""Turn an isolated GPUI walkthrough log into a readable coverage and teaching report."""
from pathlib import Path
import sys
rows=Path(sys.argv[1]).read_text().splitlines()
root=Path(__file__).resolve().parents[1]
def data(name):return (root/'data'/f'{name}.txt').read_text().strip()
cases=data('inquiry').splitlines()
diagrams=data('figures').splitlines()
links=data('generated/bridges').split('\n\n')
idx=data('generated/index').splitlines()
lessons=data('generated/lessons').split('\n\n')
assert len(rows)==len(cases)==len(diagrams)==len(links)==len(idx)==len(lessons)
report=['# 142 课学习检查与应用回放','',
'适用版本为 LHard 0.7。保持现有课数，逐课核对能否读图、提出相反解释、选取有效观测和完成独立计算。下表列出每课补讲切入点、读图问题、区分两种解释的观测和一次应用回放的读数。做题前请先合上这份检查表。','',
'## 这份记录能证明什么','',
'内容审阅和应用回放分开进行。测试构建使用临时空档案，在真实 GPUI 窗口按课序驱动应用内部动作。每课切换三段原理、展开读图、打开实验和保存读数、试无区分力的测点、预测及判因、走过讲解自检、输入数字并走错题重试。参数课另核对反推集合。最后从磁盘重新读进度。','',
'回放使用内置答案检查交互和存档，不能独立证明题解正确。它没有逐屏人工点击、评判口述或完成 142 份实物作业。模拟外的任务仍需用实际器材、原始记录和独立复现核验。','',
'**读数约定**　参数课固定第三个 y，比较第一和第三个 x。通用实验从初始值推进第一个控制项一格。读数用于确认页面和实验的对应关系，不是本课实算题答案。电路图是教学示意，不能用来直接加工或接电。','',
'## 仍需独立验收的地方','',
'- 早期电路从电荷、电位差和仪表开始。01.04 用空板查孔组，01.05 才用带元件的面包板。通用实验的数值不替代手册、仪器和实物。','- P07 先做指示板，后做 Pico 载板。两个工程的连接器位号含义不同。必须把网络核对、封装与方向、真实 ERC 与 DRC、制造文件和首件测试分开。','- P08 区分丢失计数与车轮停转、请求撤销与机械停稳。从 50 ms 回放到实车还需核实标定、独立动力切断、停距和防止自行重启。','- P09 的验收线应在测试前冻结。课程中的明确数值限于题设，无法构成工业产品认证或学习效果验证。','']
prev=''
for row,a,f,b,t,l in zip(rows,cases,diagrams,links,idx,lessons):
 code,key,title,answer,readout=row.split('\t')
 ident,topic,_,scenario,_,_,common,_,probe,*_=a.split('|')
 num,pr,_=b.splitlines()[0].split('|')
 tag,stage,unit,job,*_=t.split('|')
 assert key==ident==tag==f.split('|')[0] and num==code and l.startswith(title+'|')
 if unit!=prev:
  report.extend(['',f'## {int(stage):02} · {unit}','','| 课号与主题 | 补讲与读图检查 | 应优先查什么 | 实验回放样本 |','|---|---|---|---|'])
  prev=unit
 report.append(f'| {code} {title} | **{topic}**　{f.split("|")[2]} | {probe} | {readout} |')
(root/'逐课回放.md').write_text('\n'.join(report)+'\n')
