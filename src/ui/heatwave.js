"use strict";
const byId=id=>document.getElementById(id);
const euros=n=>"€"+n.toLocaleString("en-GB");
const info = {
  priority: ["Which site comes first?", "A permanent line uses six certified reels and one crew. Choose a site to preview the commitment."],
  mandate: ["One emergency order", "Two reels sit in storage. There’s an even chance they can be certified. You can buy one inspection or one generator rental."],
  dispatch: ["The buyer is ready", "The money is reserved. The buyer needs your signal to send order E1. Try losing the reply to see what the council can still control."],
  uncertain: ["Did the order go through?", "The connection dropped after dispatch. The buyer has no receipt. Order E1 might still cost €5,000."],
  stopped: ["The mandate is closed", "You stopped future work. The original order was already sent. Its hold stays in place until the receipt arrives."],
  sign: ["Sign off on the works", "The emergency window has closed. Check the remaining materials before you sign."],
  end: ["The heatwave arrives", "The crews are back. Here’s how the valley will cope."]
};
function inventory(v) {
  const {state:s, resources:r}=v;
  ["water","cold"].forEach((id,i)=>{
    const pin=byId(id);
    pin.className="pin"+(s.lines.includes(id)?" active":"");
    pin.innerHTML="<strong>"+["Waterworks","Cold store"][i]+"</strong><span>"+v.coverage[i]+"</span>";
  });
  byId("depot").textContent=s.finding==="pass"?"2 reels certified":s.finding==="fail"?"2 reels failed inspection":"2 reels in quarantine";
  const labels={money:"Budget",copper:"Copper reels",crews:"Crews",carbon:"Carbon (t CO₂e)"};
  byId("funds").innerHTML='<div class="eyebrow">Council inventory</div><table aria-label="Resource balances"><thead><tr><th>Resource</th><th>Free</th><th>Held</th><th>Used</th></tr></thead><tbody>'+
    Object.keys(labels).map(id=>"<tr><th>"+labels[id]+"</th>"+["free","held","used"].map(k=>"<td>"+(id==="money"?euros(r[id][k]):r[id][k])+"</td>").join("")+"</tr>").join("")+
    '</tbody></table><p class="note">'+(r.copper.quarantined?"Two extra reels are excluded until they pass inspection.":"The stored reels now count toward the certified total.")+"</p>";
}
function summary(now,before) {
  const labels=["Waterworks","Cold store","Total cost","Free reels"];
  const cells=card=>card.map((value,i)=>"<td>"+(i===2?euros(value):value)+"</td>");
  return "<table><thead><tr><th>Outcome</th>"+(before?"<th>Previous</th>":"")+"<th>This path</th></tr></thead><tbody>"+
    labels.map((label,i)=>"<tr><th>"+label+"</th>"+(before?cells(before)[i]:"")+cells(now)[i]+"</tr>").join("")+"</tbody></table>";
}
const heading="#decision h2";
function render(v) {
  inventory(v);
  const {state:s,journal,old,cut,choices,comparison}=v;
  const panel=byId("decision");
  const [title,body]=info[s.phase];
  const face=old?"Reviewing decision "+cut:s.phase==="end"?"Council report":"Decision "+(cut+1);
  let html='<div class="eyebrow">'+face+'</div><h2 tabindex="-1">'+title+'</h2><p>'+body+'</p>';
  if(journal.length) html+='<div class="hint">'+journal.at(-1).note+'</div>';
  if(old) html+='<button class="cta" id="fork">Continue from here</button><button id="return">Return to latest</button>';
  else if(s.phase==="end") html+=summary(v.card)+'<button class="cta" id="again">Try another path</button>';
  else {
    if(v.order) html+='<div class="small">'+v.order+' · E1'+(s.withdrawn?" · Mandate withdrawn":"")+'</div>';
    html+='<div class="choices">'+choices.map(c=>'<button class="choice" data-command="'+c.id+'">'+c.name+'<span>'+c.tag+'</span></button>').join("")+'</div><div class="hint" id="preview"></div><button class="cta" id="confirm"></button>';
  }
  panel.innerHTML=html;
  if(old){
    byId("fork").onclick=()=>act({type:"branch"},heading);
    byId("return").onclick=()=>act({type:"latest"},heading);
  } else if(s.phase==="end") byId("again").onclick=()=>act({type:"again"},heading);
  else {
    const buttons=panel.querySelectorAll(".choice");
    function pick(c) {
      for(const b of buttons)b.setAttribute("aria-pressed",b.dataset.command===c.id);
      byId("preview").className=c.blocked?"hint warning":"hint";
      byId("preview").textContent=c.detail;
      byId("confirm").disabled=c.blocked;
      byId("confirm").textContent=c.blocked?"Insufficient copper":"Confirm · "+c.name;
      byId("confirm").onclick=()=>act({type:"choose",action:c.id},heading);
    }
    buttons.forEach((b,i)=>b.onclick=()=>pick(choices[i]));
    pick(choices.find(c=>!c.blocked));
  }
  byId("comparison").hidden=!comparison;
  byId("comparison").innerHTML=comparison?'<div class="eyebrow">Same valley · Two paths</div><h2>Compare endings</h2><p>'+comparison.difference+'</p>'+summary(v.card,comparison.card):"";
  byId("historyTitle").textContent="Decision journal · "+cut+" of "+v.length;
  byId("position").textContent="After decision "+cut;
  byId("cut").max=v.length;
  byId("cut").value=cut;
  byId("branch").disabled=byId("present").disabled=!old;
  byId("log").innerHTML=journal.map(row=>"<li><strong>"+row.name+"</strong> — "+row.note+"</li>").join("");
}
byId("cut").onchange=e=>act({type:"seek",cut:e.target.valueAsNumber},"#cut");
byId("present").onclick=()=>act({type:"latest"},heading);
byId("branch").onclick=()=>act({type:"branch"},heading);
byId("new").onclick=()=>{if(confirm("Discard both paths and start a new valley?"))act(null,heading);};
const act=connect("heat",render);
