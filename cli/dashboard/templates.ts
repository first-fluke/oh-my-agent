const TW_HEAD = `<meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="referrer" content="no-referrer">
<script src="https://cdn.tailwindcss.com"></script>
<script>tailwind.config={theme:{extend:{colors:{bg:'#0f0b1a',surface:'#1a1428','surface-2':'#241e33',bd:'#3d2e5c',purple:{DEFAULT:'#9b59b6',light:'#c39bd3',dark:'#6c3483'},dim:'#8a7da0',ok:'#2ecc71',err:'#e74c3c',warn:'#f1c40f',cyan:'#1abc9c'}}}}</script>`;

export const RECAP_HTML = `<!DOCTYPE html>
<html lang="en">
<head>
${TW_HEAD}
<title>oh-my-agent - Recap Graph</title>
<style>
.filter-btn{transition:opacity .2s}.filter-btn.off{opacity:.3}
#panel{right:-380px;transition:right .3s}.panel-open{right:0!important}
.hm-bar{border-radius:2px 2px 0 0;min-width:2px}
.hm-bar:hover{opacity:.8}
.tool-badge{display:inline-block;padding:2px 6px;border-radius:4px;font-size:11px;margin:2px}
</style>
</head>
<body class="bg-[#0d1117] text-gray-200 font-sans overflow-hidden">
<div class="fixed top-4 left-4 z-10 flex gap-2 items-center flex-wrap max-w-md" id="controls">
  <select id="window" class="bg-[#161b22] text-gray-200 border border-gray-700 rounded-md px-2.5 py-1.5 text-[13px]">
    <option value="1d">Today</option><option value="3d">3 Days</option>
    <option value="7d" selected>7 Days</option><option value="2w">2 Weeks</option><option value="30d">30 Days</option>
  </select>
  <input id="topK" type="number" min="0" max="50" value="" placeholder="Top K" class="bg-[#161b22] text-gray-200 border border-gray-700 rounded-md px-2.5 py-1.5 text-[13px] w-20">
  <button id="refresh" class="bg-green-700 hover:bg-green-600 text-white border-none rounded-md px-3 py-1.5 text-[13px] cursor-pointer">Refresh</button>
</div>
<div class="fixed top-[52px] left-4 z-10 flex gap-1.5" id="filters"></div>
<div class="fixed hidden bg-[#1c2128] border border-gray-700 rounded-lg p-3 text-[13px] pointer-events-none z-20 max-w-[280px] shadow-lg" id="tooltip"></div>
<div class="fixed top-4 right-4 text-[13px] opacity-70 text-right" id="stats"></div>
<div id="panel" class="fixed top-0 w-[380px] h-screen bg-[#161b22] border-l border-gray-700 z-[15] flex flex-col shadow-[-4px_0_12px_rgba(0,0,0,.4)]">
  <div class="px-4 py-3.5 border-b border-gray-700 flex justify-between items-center">
    <h3 class="text-sm font-semibold" id="panel-title">Prompts</h3>
    <button id="panel-close" class="bg-transparent border-none text-gray-500 text-lg cursor-pointer">&times;</button>
  </div>
  <div class="flex-1 overflow-y-auto" id="panel-body"></div>
</div>
<div class="fixed bottom-[62px] left-4 text-[11px] text-gray-500 z-10">Activity by hour</div>
<div class="fixed bottom-0 inset-x-0 h-[60px] bg-[#0d1117] border-t border-[#21262d] z-10 flex items-end px-4 gap-px" id="heatmap"></div>
<svg class="w-screen h-[calc(100vh-60px)]"></svg>
<script src="https://cdn.jsdelivr.net/npm/d3@7/dist/d3.min.js"></script>
<script>
const TC={claude:'#f0a030',gemini:'#4a90d9',codex:'#3fb950',qwen:'#a371f7',cursor:'#768390',grok:'#00d4ff'};
const TOOLS=['claude','gemini','codex','qwen','cursor','grok'];
const activeTools=new Set(TOOLS);
let rawData=null;
const AUTH_TOKEN=window.__OMA_DASHBOARD_TOKEN__||'';
const AUTH_HEADERS={'X-OMA-Dashboard-Token':AUTH_TOKEN};

const filtersEl=document.getElementById('filters');
TOOLS.forEach(t=>{
  const btn=document.createElement('button');
  btn.className='filter-btn';btn.textContent=t;
  btn.style.color=TC[t];btn.style.borderColor=TC[t];
  btn.onclick=()=>{
    if(activeTools.has(t)){activeTools.delete(t);btn.classList.add('off')}
    else{activeTools.add(t);btn.classList.remove('off')}
    if(rawData)renderAll(rawData);
  };
  filtersEl.appendChild(btn);
});

const svg=d3.select('svg'),width=window.innerWidth,height=window.innerHeight-60;
svg.attr('viewBox',[0,0,width,height]);
const g=svg.append('g');
svg.call(d3.zoom().scaleExtent([.1,8]).on('zoom',e=>g.attr('transform',e.transform)));
let simulation;
const linkG=g.append('g'),nodeG=g.append('g'),labelG=g.append('g');

document.getElementById('panel-close').onclick=()=>document.getElementById('panel').classList.remove('panel-open');

function showPanel(project,entries){
  const panel=document.getElementById('panel');
  document.getElementById('panel-title').textContent=project;
  const body=document.getElementById('panel-body');
  const items=entries.filter(e=>activeTools.has(e.tool)&&(e.project||'(unknown)')===project)
    .sort((a,b)=>b.timestamp-a.timestamp);
  body.innerHTML=items.slice(0,100).map(e=>{
    const d=new Date(e.timestamp);
    const time=d.toLocaleString('en-GB',{month:'short',day:'numeric',hour:'2-digit',minute:'2-digit',hour12:false});
    return '<div class="px-4 py-2.5 border-b border-[#21262d] text-xs leading-relaxed"><div class="text-gray-500 text-[11px] mb-1"><span class="inline-block w-2 h-2 rounded-full mr-1" style="background:'+TC[e.tool]+'"></span>'
      +e.tool+' &middot; '+time+'</div>'+escHtml(e.prompt.slice(0,300))+'</div>';
  }).join('');
  if(items.length>100)body.innerHTML+='<div class="px-4 py-2.5 text-gray-500 text-xs">+'+(items.length-100)+' more...</div>';
  panel.classList.add('panel-open');
}
function escHtml(s){return s.replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;')}

function renderHeatmap(entries){
  const hm=document.getElementById('heatmap');
  const hours=Array.from({length:24},()=>({}));
  entries.filter(e=>activeTools.has(e.tool)).forEach(e=>{
    const h=new Date(e.timestamp).getHours();
    hours[h][e.tool]=(hours[h][e.tool]||0)+1;
  });
  const totals=hours.map(h=>Object.values(h).reduce((s,v)=>s+v,0));
  const max=Math.max(...totals,1);
  hm.innerHTML=hours.map((toolCounts,i)=>{
    const total=totals[i];
    const barH=Math.max(2,Math.round(total/max*48));
    const label=String(i).padStart(2,'0')+':00';
    if(!total)return '<div class="flex-1 hm-bar" style="height:2px;background:#21262d" title="'+label+': 0"></div>';
    const stacks=Object.entries(toolCounts).sort(([,a],[,b])=>b-a)
      .map(([t,c])=>{const sh=Math.max(1,Math.round(c/total*barH));return '<div style="height:'+sh+'px;background:'+TC[t]+'"></div>'}).join('');
    return '<div class="flex-1 hm-bar flex flex-col-reverse" style="height:'+barH+'px" title="'+label+': '+total+' prompts">'+stacks+'</div>';
  }).join('');
}

async function load(){
  const w=document.getElementById('window').value;
  const t=document.getElementById('topK').value;
  const params=new URLSearchParams({window:w});
  if(t)params.set('top',t);
  const res=await fetch('/api/recap?'+params,{headers:AUTH_HEADERS});
  if(!res.ok){
    document.getElementById('stats').textContent='Failed to load recap data';
    return;
  }
  rawData=await res.json();
  if(!rawData||!Array.isArray(rawData.entries)){
    document.getElementById('stats').textContent='Invalid recap data';
    return;
  }
  renderAll(rawData);
}

function buildClientGraph(entries){
  const projMap={};
  entries.forEach(e=>{
    const p=e.project||'(unknown)';
    if(!projMap[p])projMap[p]={count:0,first:Infinity,last:0,tools:{}};
    const pm=projMap[p];pm.count++;pm.first=Math.min(pm.first,e.timestamp);pm.last=Math.max(pm.last,e.timestamp);
    pm.tools[e.tool]=(pm.tools[e.tool]||0)+1;
  });
  const nodes=Object.entries(projMap).map(([id,d])=>{
    const primary=Object.entries(d.tools).sort(([,a],[,b])=>b-a)[0][0];
    return{id,label:id,count:d.count,duration:d.last-d.first,tools:d.tools,primaryTool:primary};
  }).sort((a,b)=>b.count-a.count);
  const nodeIds=new Set(nodes.map(n=>n.id));
  const edgeMap={};
  const sorted=[...entries].sort((a,b)=>a.timestamp-b.timestamp);
  for(let i=0;i<sorted.length;i++){const a=sorted[i];const pA=a.project||'(unknown)';if(!nodeIds.has(pA))continue;
    for(let j=i+1;j<sorted.length;j++){const b=sorted[j];if(b.timestamp-a.timestamp>1800000)break;
      const pB=b.project||'(unknown)';if(pB===pA||!nodeIds.has(pB))continue;
      const k=[pA,pB].sort().join('|||');edgeMap[k]=(edgeMap[k]||0)+1}}
  const edges=Object.entries(edgeMap).map(([k,w])=>{const[s,t]=k.split('|||');return{source:s,target:t,weight:w}});
  return{nodes,edges};
}

function renderAll(data){
  const filtered=data.entries.filter(e=>activeTools.has(e.tool));
  renderGraph(filtered);
  renderHeatmap(data.entries);
}

function renderGraph(entries){
  const{nodes,edges}=buildClientGraph(entries);
  if(!nodes.length){
    document.getElementById('stats').textContent='No data';
    linkG.selectAll('*').remove();nodeG.selectAll('*').remove();labelG.selectAll('*').remove();return;
  }

  const totalPrompts=nodes.reduce((s,n)=>s+n.count,0);
  document.getElementById('stats').innerHTML='Prompts: <b>'+totalPrompts+'</b> &middot; Projects: <b>'+nodes.length+'</b>';

  const maxCount=d3.max(nodes,d=>d.count)||1;
  const r=d3.scaleSqrt().domain([1,maxCount]).range([8,40]);

  if(simulation)simulation.stop();
  simulation=d3.forceSimulation(nodes)
    .force('link',d3.forceLink(edges).id(d=>d.id).distance(120).strength(d=>Math.min(d.weight/5,.8)))
    .force('charge',d3.forceManyBody().strength(-200))
    .force('center',d3.forceCenter(width/2,height/2))
    .force('collision',d3.forceCollide().radius(d=>r(d.count)+4));

  linkG.selectAll('*').remove();
  const link=linkG.selectAll('line').data(edges).join('line')
    .attr('stroke','#30363d').attr('stroke-width',d=>Math.min(d.weight,6)).attr('stroke-opacity',.6);

  const pie=d3.pie().sort(null).value(d=>d.value);
  nodeG.selectAll('*').remove();
  const node=nodeG.selectAll('g').data(nodes).join('g').style('cursor','pointer')
    .call(d3.drag().on('start',(e,d)=>{if(!e.active)simulation.alphaTarget(.3).restart();d.fx=d.x;d.fy=d.y})
    .on('drag',(e,d)=>{d.fx=e.x;d.fy=e.y})
    .on('end',(e,d)=>{if(!e.active)simulation.alphaTarget(0);d.fx=null;d.fy=null}));

  node.each(function(d){
    const radius=r(d.count);const arc=d3.arc().innerRadius(0).outerRadius(radius);
    const slices=Object.entries(d.tools).filter(([,v])=>v>0).map(([tool,value])=>({tool,value}));
    if(!slices.length)slices.push({tool:'cursor',value:1});
    d3.select(this).selectAll('path').data(pie(slices)).join('path')
      .attr('d',arc).attr('fill',s=>TC[s.data.tool]||'#768390').attr('stroke','#0d1117').attr('stroke-width',1.5);
    d3.select(this).append('circle').attr('r',radius).attr('fill','none').attr('stroke','#0d1117').attr('stroke-width',2);
  });

  node.on('mouseover',(e,d)=>{
    const tip=document.getElementById('tooltip');
    const tools=Object.entries(d.tools).sort(([,a],[,b])=>b-a).filter(([,v])=>v>0)
      .map(([t,c])=>'<span class="tool-badge" style="background:'+TC[t]+'">'+t+': '+c+' ('+Math.round(100*c/d.count)+'%)</span>').join(' ');
    const dm=Math.round(d.duration/60000);
    const dur=d.duration<=0?'<1min':dm>=60?Math.floor(dm/60)+'h '+dm%60+'m':dm+'min';
    tip.innerHTML='<b>'+escHtml(String(d.label))+'</b><br>Prompts: '+d.count+' &middot; '+dur+'<br>'+tools;
    tip.classList.remove('hidden');tip.style.left=(e.pageX+12)+'px';tip.style.top=(e.pageY-12)+'px';
  }).on('mousemove',e=>{
    const tip=document.getElementById('tooltip');tip.style.left=(e.pageX+12)+'px';tip.style.top=(e.pageY-12)+'px';
  }).on('mouseout',()=>{document.getElementById('tooltip').classList.add('hidden')});

  node.on('click',(e,d)=>{e.stopPropagation();showPanel(d.id,rawData.entries)});

  labelG.selectAll('*').remove();
  labelG.selectAll('text').data(nodes).join('text')
    .text(d=>d.label).attr('font-size',11).attr('fill','#e6edf3')
    .attr('text-anchor','middle').attr('dy',d=>r(d.count)+14).style('pointer-events','none');

  simulation.on('tick',()=>{
    link.attr('x1',d=>d.source.x).attr('y1',d=>d.source.y).attr('x2',d=>d.target.x).attr('y2',d=>d.target.y);
    node.attr('transform',d=>'translate('+d.x+','+d.y+')');
    labelG.selectAll('text').attr('x',(_,i)=>nodes[i].x).attr('y',(_,i)=>nodes[i].y);
  });
}

svg.on('click',()=>document.getElementById('panel').classList.remove('panel-open'));

document.getElementById('refresh').onclick=load;
document.getElementById('window').onchange=load;
load();
</script>
</body>
</html>`;
