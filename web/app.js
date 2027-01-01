const $=id=>document.getElementById(id);
let demo=false;
const fields=[['temperature','Temperature',' °C'],['humidity','Humidity','%'],['co2','CO₂',' ppm'],['light','Light',' lx']];
function draw(rows){
  const current=rows[0];
  $('mode').textContent=demo?'Sample data':current?'Live readings':'Waiting for sensor';
  $('updated').textContent=current?'Last reading: '+new Date(current.time).toLocaleString():'Connect the sensor or explore sample data.';
  $('metrics').replaceChildren(...fields.map(([key,label,unit])=>{
    const card=document.createElement('article');card.className='metric';
    const name=document.createElement('small');name.textContent=label;
    const value=document.createElement('strong');value.textContent=current?current[key]+unit:'—';
    card.append(name,value);return card;
  }));
  const c=$('chart'),ctx=c.getContext('2d');ctx.clearRect(0,0,c.width,c.height);
  ctx.strokeStyle='#d6e5e2';
  for(let i=0;i<5;i++){const y=15+i*52;ctx.beginPath();ctx.moveTo(0,y);ctx.lineTo(900,y);ctx.stroke();}
  if(rows.length){
    const points=rows.slice().reverse(),max=Math.max(1000,...points.map(r=>r.co2));
    ctx.strokeStyle='#28786e';ctx.lineWidth=4;ctx.beginPath();
    points.forEach((r,i)=>{const x=8+i*884/Math.max(1,points.length-1),y=222-r.co2/max*200;i?ctx.lineTo(x,y):ctx.moveTo(x,y);});ctx.stroke();
  }
  $('note').textContent=rows.length+' recent readings · chart scaled to the highest value or 1000 ppm.';
}
async function refresh(){
  if(demo){draw(Array.from({length:60},(_,i)=>({temperature:22.4,humidity:46,co2:620+Math.round(90*Math.sin(i/9)),light:240,time:Date.now()-i*60000})));return;}
  try{const r=await fetch('/api/readings');if(!r.ok)throw Error();draw(await r.json());}
  catch{$('mode').textContent='Disconnected';}
}
$('sample').onclick=()=>{demo=!demo;$('sample').textContent=demo?'Back to sensor':'Sample data';refresh();};
refresh();setInterval(refresh,15000);
