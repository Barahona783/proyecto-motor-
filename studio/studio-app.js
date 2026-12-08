const $=id=>document.getElementById(id);
const on=(id,ev,fn)=>$(id)?.addEventListener(ev,fn);
const clamp=(v,a,b)=>Math.max(a,Math.min(b,v));
const poly=(ctx,pts,fill,stroke)=>{
  ctx.beginPath();pts.forEach(([x,y],i)=>i?ctx.lineTo(x,y):ctx.moveTo(x,y));ctx.closePath();
  if(fill){ctx.fillStyle=fill;ctx.fill()}if(stroke){ctx.strokeStyle=stroke;ctx.lineWidth=1.5;ctx.stroke()}
};
const line=(ctx,a,b,col,w=1)=>{
  ctx.strokeStyle=col;ctx.lineWidth=w;ctx.beginPath();
  ctx.moveTo(a[0],a[1]);ctx.lineTo(b[0],b[1]);ctx.stroke();
};

class Kernel{
  constructor(items){this.items=items;this.ev={};this.running=0;this.time=0;this.ticks=0}
  on(k,f){(this.ev[k]=this.ev[k]||[]).push(f)}
  emit(k,d){(this.ev[k]||[]).forEach(f=>f(d))}
  get(id){return this.items.find(x=>x.id===id)||null}
  step(dt){if(!this.running)return;this.time+=dt;this.ticks++;this.emit("tick",this)}
}

const SPECS={
  actor:{p:"Actor",c:"#4fa3e3",w:32,d:32,h:54,ctrl:1,sp:150},
  cube:{p:"Mesh",c:"#7c8594",w:64,d:64,h:46,ctrl:0,sp:0},
  ramp:{p:"Ramp",c:"#9aa2b1",w:84,d:66,h:50,ctrl:0,sp:0},
  trigger:{p:"Trig",c:"#e0a838",w:54,d:54,h:24,ctrl:0,sp:0}
};

class App{
  constructor(){
    this.k=new Kernel([
      {id:"Player",kind:"actor",x:0,y:0,z:0,w:32,d:32,h:54,color:"#4fa3e3",ctrl:1,sp:150},
      {id:"Mesh_1",kind:"cube",x:85,y:-35,z:0,w:66,d:66,h:48,color:"#7c8594",ctrl:0,sp:0},
      {id:"Ramp_1",kind:"ramp",x:10,y:-115,z:0,w:86,d:66,h:50,color:"#9aa2b1",ctrl:0,sp:0},
      {id:"Trig_1",kind:"trigger",x:-80,y:-60,z:0,w:54,d:54,h:24,color:"#e0a838",ctrl:0,sp:0,fired:0}
    ]);
    this.cam={cx:320,cy:205,yaw:.78,pitch:.55,zoom:1};
    this.mode="move";this.kind="cube";this.outMode="rt";this.sel="Player";this.tgt="Player";this.nsel="n1";
    this.keys={};this.vz=0;this.cnt=1;this.ncnt=1;this.last=0;this.raf=0;this.drag=0;this.pt={x:0,y:0};
    this.nodes=[{id:"n1",lbl:"Node_1",tr:"trigger",act:"color"},{id:"n2",lbl:"Node_2",tr:"interact",act:"jump"}];
    this.logs=["[Studio] Ready."];
    this.k.on("trig",z=>{this.log("trig: "+z.id);this.run("trigger")});
    this.k.on("act",()=>{this.log("key E");this.run("interact")});
    this.bind();this.render();
  }
  proj(x,y,z){
    const c=this.cam,cy=Math.cos(c.yaw),sy=Math.sin(c.yaw),rx=x*cy-y*sy,ry=x*sy+y*cy;
    return[c.cx+rx*c.zoom,c.cy+(ry*c.pitch-z)*c.zoom,ry];
  }
  log(m){this.logs.unshift(`[${this.k.time.toFixed(1)}s] ${m}`);this.logs.length=Math.min(this.logs.length,9);if($("log"))$("log").textContent=this.logs.join("\n")}
  addEnt(kind,x,y){
    const s=SPECS[kind]||SPECS.cube,id=`${s.p}_${++this.cnt}`;
    this.k.items.push({id,kind,x:clamp(Math.round(x),-180,180),y:clamp(Math.round(y),-180,180),z:0,w:s.w,d:s.d,h:s.h,color:s.c,ctrl:s.ctrl,sp:s.sp,fired:0});
    this.sel=id;this.log("Add "+id);this.render();
  }
  run(f){this.nodes.forEach(n=>{if(!f||n.tr===f)this.doAct(n.act,n.id)});this.drawGraph()}
  doAct(a,nid){
    const t=this.k.get(this.tgt)||this.k.get(this.sel)||this.k.items[0];if(!t)return;
    const pal=["#4fa3e3","#4ec970","#e0a838","#d96b9d","#9b72cf"];
    if(a==="color")t.color=pal[this.k.ticks%pal.length];
    if(a==="jump"){this.vz=185;if(t.z<=0)t.z=2}
    if(a==="spawn")this.addEnt(this.kind,t.x+25,t.y+25);
    this.log(`[${nid}] ${a}->${t.id}`);this.draw3D();
  }
  setMode(m){
    this.mode=m;
    ["move","place","orbit"].forEach(x=>$("m-"+x)?.classList.toggle("act",x===m));
    if($("hud-mode"))$("hud-mode").textContent=`${m.toUpperCase()} · Grid`;
  }
  bind(){
    on("b-play","click",()=>{
      if(this.k.running)return;this.k.running=1;$("led")?.classList.add("on");this.last=performance.now();
      const loop=now=>{if(!this.k.running)return;const dt=Math.min(.05,(now-this.last)/1e3);this.last=now;this.k.step(dt);this.sim(dt);this.draw3D();this.updBadge();this.raf=requestAnimationFrame(loop)};
      this.raf=requestAnimationFrame(loop);
    });
    on("b-stop","click",()=>{this.k.running=0;$("led")?.classList.remove("on");cancelAnimationFrame(this.raf);this.updBadge();this.drawOut()});
    on("b-key","click",()=>$("sink")?.focus());
    on("b-add","click",()=>{const b=this.k.get(this.tgt)||this.k.items[0];this.addEnt(this.kind,(b?.x||0)+25,(b?.y||0)+25)});
    on("s-kind","change",e=>this.kind=e.target.value);
    on("s-tgt","change",e=>{this.tgt=this.sel=e.target.value;this.render()});
    ["move","place","orbit"].forEach(m=>on("m-"+m,"click",()=>this.setMode(m)));
    on("z-in","click",()=>{this.cam.zoom=clamp(+(this.cam.zoom+.15).toFixed(2),.6,1.8);this.draw3D()});
    on("z-out","click",()=>{this.cam.zoom=clamp(+(this.cam.zoom-.15).toFixed(2),.6,1.8);this.draw3D()});
    on("z-rst","click",()=>{this.cam={cx:320,cy:205,yaw:.78,pitch:.55,zoom:1};this.draw3D()});
    on("b-del","click",()=>{if(!this.sel)return;this.k.items=this.k.items.filter(x=>x.id!==this.sel);this.sel=this.k.items[0]?.id||null;if(!this.k.get(this.tgt))this.tgt=this.sel;this.render()});
    on("b-nadd","click",()=>{const id="n"+(++this.ncnt);this.nodes.push({id,lbl:"Node_"+this.ncnt,tr:"interact",act:"color"});this.nsel=id;this.drawNodes()});
    on("b-nrun","click",()=>this.run(null));
    on("o-rt","click",()=>{this.outMode="rt";this.drawOut()});on("o-js","click",()=>{this.outMode="js";this.drawOut()});

    document.querySelectorAll(".tab").forEach(t=>t.addEventListener("click",()=>{
      const v=t.dataset.v;
      document.querySelectorAll(".tab").forEach(x=>x.classList.toggle("on",x===t));
      document.querySelectorAll(".view").forEach(x=>x.classList.toggle("on",x.id==="v-"+v));
      if(v==="grp")this.drawNodes();if(v==="json")this.drawOut();
    }));

    const kmap=(k,d)=>{k=(k||"").toLowerCase();if(k==="w"||k==="arrowup")this.keys.u=d;if(k==="s"||k==="arrowdown")this.keys.d=d;if(k==="a"||k==="arrowleft")this.keys.l=d;if(k==="d"||k==="arrowright")this.keys.r=d;if(k===" ")this.keys.j=d;if(d&&k==="e")this.k.emit("act")};
    window.addEventListener("keydown",e=>kmap(e.key,1));window.addEventListener("keyup",e=>kmap(e.key,0));
    on("sink","input",e=>{const c=(e.target.value||"").slice(-1).toLowerCase();e.target.value="";if(!c)return;if(c==="e")return this.k.emit("act");this.keys={u:c==="w",d:c==="s",l:c==="a",r:c==="d",j:c===" "};setTimeout(()=>this.keys={},180)});

    const cv=$("c3d");if(!cv)return;
    const pt=e=>{const r=cv.getBoundingClientRect();return{x:(e.clientX-r.left)*cv.width/(r.width||1),y:(e.clientY-r.top)*cv.height/(r.height||1)}};
    cv.addEventListener("pointerdown",e=>{
      try{cv.setPointerCapture(e.pointerId)}catch(_){}
      const p=pt(e);this.pt=p;
      if(this.mode==="place"){const c=this.cam,rx=(p.x-c.cx)/c.zoom,ry=(p.y-c.cy)/(c.zoom*c.pitch),cy=Math.cos(-c.yaw),sy=Math.sin(-c.yaw);return this.addEnt(this.kind,rx*cy-ry*sy,rx*sy+ry*cy)}
      if(this.mode==="move")for(let i=this.k.items.length-1;i>=0;i--){const it=this.k.items[i],s=this.proj(it.x,it.y,it.z+it.h*.4);if(Math.hypot(p.x-s[0],p.y-s[1])<=34*this.cam.zoom){this.sel=this.tgt=it.id;this.drag=1;return this.render()}}
      this.drag=1;
    });
    cv.addEventListener("pointermove",e=>{
      if(!this.drag)return;const p=pt(e),dx=p.x-this.pt.x,dy=p.y-this.pt.y;this.pt=p;
      if(this.mode==="orbit"){this.cam.yaw+=dx*.012;this.cam.pitch=clamp(this.cam.pitch+dy*.008,.25,.95);return this.draw3D()}
      const s=this.k.get(this.sel);
      if(s){s.x=clamp(Math.round(s.x+dx/this.cam.zoom),-180,180);s.y=clamp(Math.round(s.y+dy/(this.cam.zoom*this.cam.pitch)),-180,180);this.updCoords(s);this.draw3D();this.drawDet()}
    });
    ["pointerup","pointercancel"].forEach(ev=>cv.addEventListener(ev,()=>this.drag=0));
  }
  sim(dt){
    const mx=(this.keys.r?1:0)-(this.keys.l?1:0),my=(this.keys.d?1:0)-(this.keys.u?1:0);
    const c=this.k.get(this.tgt)||this.k.items.find(x=>x.ctrl);if(!c||!c.ctrl)return;
    if(mx||my){c.x=clamp(Math.round(c.x+mx*c.sp*dt),-180,180);c.y=clamp(Math.round(c.y+my*c.sp*dt),-180,180)}
    if(this.keys.j&&c.z<=.2)this.vz=180;
    if(c.z>0||this.vz>0){this.vz-=450*dt;c.z=Math.max(0,+(c.z+this.vz*dt).toFixed(1));if(!c.z&&this.vz<0)this.vz=0}
    this.k.items.forEach(z=>{if(z.kind!=="trigger")return;const inside=Math.abs(c.x-z.x)<z.w*.65&&Math.abs(c.y-z.y)<z.d*.65;if(inside&&!z.fired){z.fired=1;this.k.emit("trig",z)}else if(!inside)z.fired=0});
    this.updCoords(c);
  }
  updCoords(e){if($("coords")&&e)$("coords").textContent=`X:${e.x} Y:${e.y} Z:${Math.round(e.z)}`;if($("hud-name"))$("hud-name").textContent=e?`${e.id} (${e.kind})`:"None"}
  updBadge(){if($("badge"))$("badge").textContent=`${this.k.running?"RUNNING":"STOPPED"} · ${this.k.ticks}t`}
  draw3D(){
    const cv=$("c3d"),ctx=cv?.getContext("2d");if(!cv||!ctx)return;
    ctx.fillStyle="#23262b";ctx.fillRect(0,0,cv.width,cv.height);
    poly(ctx,[this.proj(-200,-200,0),this.proj(200,-200,0),this.proj(200,200,0),this.proj(-200,200,0)],"#282c32","#3b4048");
    for(let k=-200;k<=200;k+=40){
      const m=k===0,col=m?"#4c525e":"#32363e";
      line(ctx,this.proj(k,-200,0),this.proj(k,200,0),col,m?1.5:1);
      line(ctx,this.proj(-200,k,0),this.proj(200,k,0),col,m?1.5:1);
    }
    this.k.items.slice().sort((a,b)=>this.proj(a.x,a.y,a.z)[2]-this.proj(b.x,b.y,b.z)[2]).forEach(e=>{
      const hw=e.w/2,hd=e.d/2,z1=e.z+e.h,zf=e.kind==="ramp"?e.z+8:z1;
      const g=[this.proj(e.x-hw,e.y-hd,0),this.proj(e.x+hw,e.y-hd,0),this.proj(e.x+hw,e.y+hd,0),this.proj(e.x-hw,e.y+hd,0)];
      const p2=this.proj(e.x+hw,e.y+hd,e.z),p3=this.proj(e.x-hw,e.y+hd,e.z);
      const t0=this.proj(e.x-hw,e.y-hd,z1),t1=this.proj(e.x+hw,e.y-hd,z1),t2=this.proj(e.x+hw,e.y+hd,zf),t3=this.proj(e.x-hw,e.y+hd,zf);
      poly(ctx,g,"rgba(0,0,0,.35)");poly(ctx,[p3,p2,t2,t3],"#3c424d");poly(ctx,[t0,t1,t2,t3],e.color,e.id===this.sel?"#f2c94c":"#1b1e23");
      if(e.id===this.sel){
        const o=this.proj(e.x,e.y,e.z+e.h*.5);
        line(ctx,o,this.proj(e.x+34,e.y,e.z+e.h*.5),"#e05252",2);
        line(ctx,o,this.proj(e.x,e.y+34,e.z+e.h*.5),"#52c46c",2);
        line(ctx,o,this.proj(e.x,e.y,e.z+e.h*.5+34),"#5294e0",2);
      }
    });
  }
  drawDet(){
    const box=$("details"),e=this.k.get(this.sel);if(!box)return;
    if(!e)return box.innerHTML='<span class="mut">No selection.</span>';
    box.innerHTML=`<div class="card"><b>${e.id}</b> <span class="mono">${e.kind}</span><div class="row" style="margin-top:6px">
      X<input id="ix" class="inp" style="width:48px" type="number" value="${e.x}">
      Y<input id="iy" class="inp" style="width:48px" type="number" value="${e.y}">
      Z<input id="iz" class="inp" style="width:48px" type="number" value="${Math.round(e.z)}">
      <input id="ic" class="inp" type="color" value="${e.color}">
    </div></div>`;
    const b=(id,fn)=>on(id,"input",ev=>{fn(ev.target.value);this.draw3D()});
    b("ix",v=>e.x=+v||0);b("iy",v=>e.y=+v||0);b("iz",v=>e.z=Math.max(0,+v||0));b("ic",v=>e.color=v);
  }
  drawGraph(){
    const cv=$("cgrp"),ctx=cv?.getContext("2d");if(!cv||!ctx)return;
    ctx.fillStyle="#181a1f";ctx.fillRect(0,0,cv.width,cv.height);
    this.nodes.slice(0,3).forEach((n,i)=>{
      const x=18+i*188,y=16,act=n.id===this.nsel;
      ctx.fillStyle="#2a2d34";ctx.fillRect(x,y,166,72);
      ctx.strokeStyle=act?"#f2c94c":"#434954";ctx.lineWidth=act?2:1;ctx.strokeRect(x,y,166,72);
      ctx.fillStyle="#e6edf3";ctx.font="600 10.5px monospace";
      ctx.fillText(n.lbl,x+7,y+18);ctx.fillText(`${n.tr}->${n.act}`,x+7,y+42);
      if(i<2)line(ctx,[x+166,y+36],[x+188,y+36],"#5294e0",1.5);
    });
  }
  drawNodes(){
    const box=$("list-node");if(!box)return;box.innerHTML="";
    this.nodes.forEach(n=>{
      const r=document.createElement("div");r.className="item"+(n.id===this.nsel?" sel":"");
      r.innerHTML=`<b>${n.lbl}</b><span class="row">
        <select class="inp mini st"><option value="trigger"${n.tr==="trigger"?" selected":""}>Trigger</option><option value="interact"${n.tr==="interact"?" selected":""}>Key E</option></select>
        <select class="inp mini sa"><option value="color"${n.act==="color"?" selected":""}>Color</option><option value="jump"${n.act==="jump"?" selected":""}>Jump</option><option value="spawn"${n.act==="spawn"?" selected":""}>Spawn</option></select>
        <button class="btn mini play br" type="button">▶</button></span>`;
      r.addEventListener("click",e=>{if(!["SELECT","BUTTON"].includes(e.target.tagName)){this.nsel=n.id;this.drawNodes()}});
      r.querySelector(".st")?.addEventListener("change",e=>{n.tr=e.target.value;this.drawGraph()});
      r.querySelector(".sa")?.addEventListener("change",e=>{n.act=e.target.value;this.drawGraph()});
      r.querySelector(".br")?.addEventListener("click",()=>{this.nsel=n.id;this.doAct(n.act,n.id);this.drawNodes()});
      box.appendChild(r);
    });
    this.drawGraph();
  }
  drawOut(){
    const o=$("out");if(!o)return;
    o.textContent=this.outMode==="js"?JSON.stringify({t:+this.k.time.toFixed(2),ticks:this.k.ticks,tgt:this.tgt,ents:this.k.items,nodes:this.nodes},null,2)
      :`Run: ${this.k.running?"YES":"NO"} | Ticks: ${this.k.ticks}\nFocus: ${this.tgt||"-"} | Items: ${this.k.items.length}`;
  }
  render(){
    this.updBadge();this.updCoords(this.k.get(this.sel));
    if($("s-tgt")){$("s-tgt").innerHTML="";this.k.items.forEach(x=>{const o=document.createElement("option");o.value=o.textContent=x.id;o.selected=x.id===this.tgt;$("s-tgt").appendChild(o)})}
    if($("list-ent")){$("list-ent").innerHTML="";this.k.items.forEach(x=>{const r=document.createElement("div");r.className="item"+(x.id===this.sel?" sel":"");r.innerHTML=`<span>${x.id}</span><span class="mut">${x.kind}</span>`;r.addEventListener("click",()=>{this.sel=this.tgt=x.id;this.render()});$("list-ent").appendChild(r)})}
    this.drawDet();this.drawNodes();this.draw3D();this.drawOut();
  }
}
window.addEventListener("DOMContentLoaded",()=>new App());
