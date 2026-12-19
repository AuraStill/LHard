// Original pixel sprites for LHard. Build once with node, then embed the PNGs in Rust.
import {deflateSync} from 'node:zlib';
import {writeFileSync} from 'node:fs';
let w,h,p;
function start(x,y){w=x;h=y;p=new Uint32Array(w*h)}
function dot(x,y,c){x=Math.round(x); y=Math.round(y);if(x>=0&&x<w&&y>=0&&y<h)p[y*w+x]=parseInt(c,16)*256+255}
function rect(x,y,a,b,c){for(let j=y;j<y+b;j++)for(let i=x;i<x+a;i++)dot(i,j,c)}
function line(x,y,a,b,c,t=1){let n=Math.max(Math.abs(x-a),Math.abs(y-b),1);for(let i=0;i<=n;i++)rect(x+i*(a-x)/n,y+i*(b-y)/n,t,t,c)}
function path(c,t,...xy){for(let i=2;i<xy.length;i+=2)line(...xy.slice(i-2,i+2),c,t)}
function quad(c,...xy){let [x,y,a,b,k,l,m,n]=xy;for(let i=0;i<=300;i++){let f=i/300;line(x+(a-x)*f,y+(b-y)*f,m+(k-m)*f,n+(l-n)*f,c)}}
function ellipse(x,y,a,b,c){for(let j=-b;j<=b;j++)for(let i=-a;i<=a;i++)if((i/a)**2+(j/b)**2<1.05)dot(x+i,y+j,c)}
function u32(i){let b=Buffer.alloc(4);b.writeUInt32BE(i>>>0);return b}
function chunk(s,b){let d=Buffer.concat([Buffer.from(s),b]),r=-1;for(let k of d){r^=k;for(let j=0;j<8;j++)r=(r>>>1)^((r&1)?0xedb88320:0)}return Buffer.concat([u32(b.length),d,u32(~r)])}
function save(name,s=4){let b=Buffer.alloc((w*s*4+1)*h*s);for(let j=0;j<h*s;j++)for(let i=0;i<w*s;i++)b.writeUInt32BE(p[Math.floor(j/s)*w+Math.floor(i/s)],j*(w*s*4+1)+1+i*4)
writeFileSync('assets/'+name+'.png',Buffer.concat([Buffer.from('89504e470d0a1a0a','hex'),chunk('IHDR',Buffer.concat([u32(w*s),u32(h*s),Buffer.from([8,6,0,0,0])])),chunk('IDAT',deflateSync(b)),chunk('IEND',Buffer.alloc(0))]))}
let ink='061319',black='040d11',slate='172c38',blue='2a4652',grey='466878',mid='719695',mint='bfead1',bright='e9ffda',lime='64ff9e',green='26ce77',forest='107256',dark='083432',sun='ffbd56',yellow='ffec90',orange='eb693e',red='fa5247';
start(232,106)
// Faint tracks behind the workbench
for(let [x,y,a,b] of [[51,34,90,48],[14,65,71,52],[33,59,64,47],[176,21,207,11],[160,63,225,55],[147,48,223,36],[162,79,221,75],[2,88,27,83]]){
let d=b>y?1:-1;
path('154739',1,x,y,x+10,y,x+10+Math.abs(b-y),b,a,b);rect(x-1,y-1,3,3,'25694a');dot(x,y,ink);rect(a-1,b-1,3,3,'25694a');dot(a,b,ink)}
for(let [x,y] of [[12,49],[65,21],[42,40],[180,9],[213,65],[202,29],[29,95],[137,96],[225,91]]){rect(x,y-2,1,5,green);rect(x-2,y,5,1,green);dot(x,y,bright)}
for(let [x,y] of [[32,30],[52,14],[22,58],[175,15],[216,43],[189,41],[55,52],[88,94],[165,89],[204,88]])rect(x,y,2,2,'349459');
ellipse(126,79,86,12,'081514');ellipse(129,78,72,10,black)
// Chassis and handle
path(ink,5,103,20,103,6,111,4,161,11,161,21);path(grey,2,103,20,103,6,111,4,161,11,161,21)
for(let x of [83,148])rect(x,74,12,10,ink)
quad(ink,73,18,103,8,189,17,156,28)
quad(mid,75,18,103,10,187,18,156,27)
quad('94b7a9',76,18,95,12,177,20,156,27)
path(mint,1,75,18,103,9,187,17)
quad(black,157,27,190,18,190,70,157,84)
quad(blue,158,29,188,20,188,68,158,81)
quad(slate,160,47,188,32,188,68,160,80)
line(160,29,187,20,grey,2)
for(let i=0;i<8;i++){let x=165+i*3;let y=33-i;rect(x,y,2,15,ink);rect(x,y+15,2,1,grey)}
for(let i=0;i<4;i++)line(166,63+i*2,183,56+i*2,ink)
for(let i=0;i<6;i++)line(103+i*6,13+i*.55,96+i*6,15+i*.55,grey)
// Slight perspective on front panel
function panel(x,y,a,b,c){for(let i=x;i<x+a;i++)rect(i,y+Math.round((i-74)*.083),1,b,c)}
panel(71,19,90,57,black);panel(73,18,86,59,ink);panel(73,19,86,56,grey);panel(73,19,85,54,mint);panel(74,20,84,53,'93b4ac');panel(75,21,82,51,'739192');panel(75,69,82,3,grey)
panel(76,22,57,46,'c7e1cf');panel(76,22,57,45,ink);panel(77,23,55,43,blue);panel(79,25,51,39,black);panel(81,26,47,37,'06342d');panel(80,28,49,33,'06342d')
for(let i=0;i<9;i++)panel(84+i*5,28,1,33,'11503f')
for(let i=0;i<7;i++)panel(82,29+i*5,45,1,'11503f')
panel(82,44,45,1,'227253');panel(104,28,1,33,'227253')
for(let [s,c] of [[4,'075e3b'],[2,'1eda71'],[1,'aaffad']]){
let prev;for(let i=0;i<=44;i++){let y=Math.round(45+Math.sin(i*.292+1.1)*10+i*.083);
if(i)line(81+i-Math.floor(s/2),prev-Math.floor(s/2),82+i-Math.floor(s/2),y-Math.floor(s/2),c,s);prev=y}}
panel(83,28,6,1,lime);panel(91,28,2,1,green);panel(119,59,6,1,green)
function knob(x,y,r,c,d){
ellipse(x+1,y+1,r+1,r+1,blue);ellipse(x,y,r+1,r+1,ink);ellipse(x,y,r,r,d);ellipse(x-1,y-1,r-1,r-1,c);line(x-1,y-1,x-1,y-r,ink)}
for(let x of [138,144,150])panel(x,23,4,2,ink)
knob(141,39,4,mint,mid);knob(152,40,4,yellow,orange)
panel(136,39,19,1,grey);knob(141,51,3,mint,grey);knob(152,52,3,mint,grey)
for(let i=0;i<4;i++){panel(136+5*i,49,4,4,ink);panel(136+5*i,49,3,3,[green,mint,sun,red][i])}
for(let x of [140,152])knob(x,65,3,grey,blue)
panel(78,69,4,2,lime);panel(84,69,7,2,ink);for(let i=0;i<6;i++)panel(116+i*3,69,2,2,blue)
// Test cables
for(let [t,c,d] of [[4,black,black],[2,red,grey],[1,'ff9673',mid]]){
path(c,t,141,65,140,75,146,85,165,90,183,88,195,81,199,71,197,66,192,63,186,65,184,69,185,75,194,87,191,94,176,99,157,98,131,90,108,90)
path(d,t,152,65,153,74,160,78,174,79,194,77,207,80,209,86,204,91,188,95,165,93,142,88,135,83,120,81,107,82)}
path(red,3,138,64,137,70);path(ink,3,150,64,149,70)
path(grey,2,95,84,117,81);path(blue,4,105,81,119,79);path(mid,1,105,81,119,79)
path(grey,2,89,91,116,89);path('bc352c',4,102,89,116,87);path(red,2,102,89,116,87)
// Development board
ellipse(60,88,41,7,black)
function pcb(x,y){return [Math.round(24+x+y*.64),Math.round(73+x*.105-y*.48)]}
function trace(c,t,...xy){let pts=[];for(let i=0;i<xy.length;i+=2)pts.push(...pcb(xy[i],xy[i+1]));path(c,t,...pts)}
for(let i=5;i>=0;i--)quad(i?i===1?forest:ink:'168563',24,73+i,74,78+i,98,60+i,48,55+i)
trace('83e0a2',1,0,0,50,0,50,37,0,37,0,0)
for(let x=3;x<=46;x+=4)for(let y of [3,32]){
let [a,b]=pcb(x,y);rect(a-1,b-4,3,6,black);rect(a,b-5,1,4,sun);dot(a,b-5,bright)}
for(let i=0;i<5;i++){trace('49bc88',1,7+i*5,6,7+i*5,10,15+i*5,16,16+i*5,27)}
for(let i=0;i<6;i++){trace(mint,2,12+i*3,10,12+i*3,26)}
quad(ink,...pcb(10,13),...pcb(29,13),...pcb(29,25),...pcb(10,25))
trace(blue,2,14,20,23,20)
rect(27,65,9,8,slate);rect(26,64,10,6,mid);rect(26,64,9,2,mint);rect(26,68,6,3,ink)
for(let [x,y,c] of [[67,67,sun],[73,68,lime],[80,67,red]]){rect(x,y-2,4,4,ink);rect(x,y-4,3,4,c);dot(x+1,y-4,bright)}
for(let [x,y,a,b,c] of [[47,61,61,58,sun],[41,70,60,72,red],[72,71,86,63,'69befc']]){
path(black,3,x,y,x,y-11,x+4,y-15,a-4,y-15,a,y-11,a,b)
path(c,2,x,y,x,y-11,x+4,y-15,a-4,y-15,a,y-11,a,b)}
// loose components
path(mid,1,37,88,48,83,63,85,70,82);path(sun,4,46,83,57,84);for(let x of [48,51,55])rect(x,83,1,4,x===51?red:blue)
for(let x=0;x<5;x++){rect(72+x*4,86,2,8,mid)}
rect(71,87,20,6,ink);rect(71,86,20,4,blue);dot(73,87,mint)
save('bench')
start(32,32);for(let j=0;j<32;j++)for(let i=0;i<32;i++)if(Math.hypot(Math.max(0,Math.abs(i-15.5)-9),Math.max(0,Math.abs(j-15.5)-9))<6)dot(i,j,ink)
for(let i=8;i<=23;i+=5){rect(i,4,2,24,green);rect(4,i,24,2,green)}
rect(6,6,20,20,lime);rect(8,8,16,16,ink);path(lime,2,10,11,14,15,10,19);rect(16,19,6,2,lime)
save('icon',32)
for(let i=0;i<9;i++){
start(24,24)
switch(i){
case 0:
path(mid,2,1,20,6,15,15,6,20,1);path(mint,1,1,20,6,15,15,6,20,1)
for(let x=6;x<17;x++){
let c=({7:orange,9:'793c23',11:red,14:forest})[x]||'e3ad65';line(x-2,19-x,x+3,24-x,c,2);dot(x-2,19-x,c=='e3ad65'?yellow:c);dot(x+3,24-x,c=='e3ad65'?'af7041':c)}
break
case 1:
rect(1,3,22,16,grey);rect(2,4,20,14,'69bada');rect(3,5,18,11,'102f44')
path('7cfcff',1,3,11,6,11,8,7,11,14,13,14,15,8,17,10,20,10)
rect(9,19,6,2,mid);rect(6,21,12,1,mint);dot(19,17,bright);break
case 2:case 4:
for(let j=5;j<=18;j+=4){rect(j,1,2,21,mid);rect(1,j,21,2,mid)}
rect(3,3,17,17,i==2?'967bdf':green);rect(5,5,13,13,i==2?'4a3882':forest);rect(7,7,9,9,i==2?'bfabff':lime);dot(4,4,bright);break
case 7:
rect(11,2,2,5,mid);rect(10,1,4,3,sun);rect(2,7,20,11,mint);rect(4,9,16,6,blue);rect(6,10,3,3,lime);rect(15,10,3,3,lime);rect(4,18,4,3,mid);rect(16,18,4,3,mid);break
case 8:
path(lime,3,2,12,8,18,19,5);break
default:
rect(2,4,20,16,forest);rect(3,5,18,14,i==3?'3d7baf':'1eae7d')
for(let x=5;x<20;x+=3){rect(x,6,2,2,sun);rect(x,16,2,2,mint)}rect(8,9,10,6,slate);rect(1,9,5,6,mid);rect(1,10,4,2,mint)
}
save('stage'+i)
}
