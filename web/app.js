const $ = id => document.getElementById(id);
let demo = false, lastAlert = '';
const fields = [['moisture','💧','Soil moisture','%'],['temperature','🌡','Temperature',' °C'],['humidity','☁','Air humidity','%'],['light','☀','Light level',' lx']];
function advice(s) {
  const a=[];
  if(s.moisture<30) a.push('Water your plant');
  if(s.light<500) a.push('Move your plant to a brighter spot');
  if(s.temperature>30) a.push('Your plant is too hot');
  if(s.temperature<15) a.push('Your plant is too cold');
  return a;
}
function render(rows) {
  if(!rows.length) { $('mode').textContent='Waiting for sensor'; $('advice').textContent='No readings yet. Connect a sensor or try sample data.'; return; }
  const s=rows[0], a=advice(s);
  $('mode').textContent=demo?'Sample data':'Live readings';
  $('advice').textContent=a.join(' · ') || 'Your plant is doing well';
  $('cards').innerHTML=fields.map(([k,icon,label,unit])=>'<article class="card"><span>'+icon+'</span><div class="value">'+s[k]+unit+'</div><small>'+label+'</small></article>').join('');
  $('updated').textContent='Last reading: '+new Date(s.time).toLocaleString('en-US');
  const c=$('chart'), x=c.getContext('2d'); x.clearRect(0,0,c.width,c.height);
  x.strokeStyle='#dce5d8'; for(let i=0;i<5;i++){let y=10+i*39;x.beginPath();x.moveTo(0,y);x.lineTo(800,y);x.stroke();}
  const points=rows.slice().reverse(); x.strokeStyle='#28734c';x.lineWidth=4;x.beginPath();
  points.forEach((p,i)=>{let xx=8+i*784/Math.max(1,points.length-1), yy=166-p.moisture*1.5;i?x.lineTo(xx,yy):x.moveTo(xx,yy);});x.stroke();
  const key=a.join('|');
  if(key && key!==lastAlert && 'Notification' in window && Notification.permission==='granted') new Notification('Plant Care',{body:a.join(' · ')});
  lastAlert=key;
}
async function refresh(){
  if(demo) {
    const now=Date.now();
    render(Array.from({length:24},(_,i)=>({moisture:24+i,temperature:23,humidity:55,light:740,time:new Date(now-i*3600000).toISOString()})));return;
  }
  try {const r=await fetch('/api/readings');if(!r.ok)throw Error();render(await r.json());}
  catch {$('mode').textContent='Disconnected';}
}
$('demo').onclick=()=>{demo=!demo;$('demo').textContent=demo?'Back to sensor':'Sample readings';refresh();};
$('notify').onclick=async()=>{if(!('Notification' in window)){$('notice').textContent='This browser does not support notifications.';return;}const p=await Notification.requestPermission();$('notice').textContent=p==='granted'?'Notifications are enabled while this page is open.':'Notifications were not permitted.';};
refresh();setInterval(refresh,15000);
