"use strict";
const $ = id => document.getElementById(id);
const table = (headers, rows) =>
  '<table class="stats"><thead><tr>' + headers.map(s => '<th>'+s+'</th>').join('') +
  '</tr></thead><tbody>' + rows.map(row=>'<tr>'+row.map(x=>'<td>'+x+'</td>').join('')+'</tr>').join('')+'</tbody></table>';
function landscape(s, haze) {
  $("towers").innerHTML=s.wind.map((y,i)=>`<use href="#tower" transform="translate(${389+i*44} ${84-(i%3)*7}) scale(${0.65+0.08*(i%3)})"/>`).join("");
  $("marsh").innerHTML=Array.from({length:s.land.marsh*4},(_,i)=>`<use href="#reed" x="${449+(i*29)%170}" y="${219+(i*17)%30-(i*29%170)/6}"/>`).join("");
  $("haze").setAttribute("stop-color",["#add5cf","#e0ce9f","#edb284"][haze]);
  const parts=[["Fields",s.land.fields,"#c38d35"],["Marsh",s.land.marsh,"#428568"],["Wind",s.wind.length,"#357583"],["Open",s.land.open,"#b5b69d"]];
  $("land").innerHTML=parts.filter(p=>p[1]).map(([,n,c])=>`<div style="background:${c};flex:${n}"></div>`).join("");
  $("key").innerHTML=parts.map(([k,n,c])=>`<span><i style="background:${c}"></i>${k} <strong>${n}</strong></span>`).join("");
}
const temperature = c => (c.surface / 1e6).toFixed(3) + " °C";
const ppm = c => (c.milliPpm / 1000).toFixed(2) + " ppm";
function annual(years) {
  const extra = years[0].climate ? ["Sector MtC","Outside MtC","CO₂","Warming"] : [];
  return table(["Year","Water / flow","Clean power","Gas burned","Food / need","Home power / need","Support",...extra],
    years.map(y=>[y.year,y.waterUsed+" / "+y.river,y.renewable,y.fuel,y.harvest+" / "+y.need,
      y.homes+" / "+y.demand,y.support,...(y.climate ? [y.climate.sector,y.climate.outside,ppm(y.climate),temperature(y.climate)] : [])]));
}
function render(v) {
  const {start:a,end:s,future:f,scenario,done}=v;
  $("pathway").value=scenario.pathway;
  $("finish").value=scenario.horizon;
  $("weather").value=scenario.weatherSeed ?? "";
  $("pathway").onchange();
  $("scenarioLabel").textContent=$("pathway").selectedOptions[0].textContent+" · "+scenario.horizon+
    (scenario.weatherSeed===null?"":" · Seed "+scenario.weatherSeed)+" · Change campaign";
  $("horizon").textContent=scenario.horizon;
  $("stamp").textContent=s.year+(done?" · The inherited delta":" · Projected landscape");
  landscape(s,v.haze);
  $("clock").innerHTML=v.clock.map(year=>`<span class="${year<a.year||done&&year<s.year?"past":year===(done?s.year:a.year)?"now":""}">${year}</span>`).join("");
  $("heading").textContent=done?"What remains":"Set the "+a.year+" plan";
  $("turn").textContent=done?s.year:`Council ${v.turn} of ${v.total}`;
  $("planning").hidden=done;
  $("end").hidden=!done;
  $("undo").disabled=!v.archive.length;
  const restart = () => {
    if (confirm("Start a fresh campaign and replace this save?")) act({type:"restart",scenario},"#heading");
  };
  $("reset").onclick=restart;
  if (!done) {
    $("budget").innerHTML=`<strong>${v.left} of ${v.votes} votes left</strong><strong>${v.metalLeft} of ${a.metal} metal left</strong>`;
    $("cards").innerHTML=v.cards.map(c=>`<button class="card" data-id="${c.id}" aria-pressed="${c.yes}" ${c.reason?"disabled":""}>
      <strong>${c.yes?"✓ ":""}${c.name}</strong><em>${c.reason || (c.votes+" vote"+(c.votes===1?"":"s")+" · "+c.metal+" metal")}</em><span>${c.detail}</span></button>`).join("");
    for(const card of document.querySelectorAll(".card")) card.onclick=()=>act({type:"toggle",project:card.dataset.id},'[data-id="'+card.dataset.id+'"]');
    for(const key of ["mill","cap","first"]) $(key).value=v.draft.policy[key];
    $("policyInfo").textContent=({
      idle:"The idle mill consumes no water or power and produces no metal.",
      mine:"Mine up to one metal yearly using 2 water and 2 power. The last 12 ore units cost 4 power each.",
      recycle:"Recycle up to one scrap yearly for 1 power. Recovered metal is available at the next council."
    })[v.draft.policy.mill];
    $("pass").textContent="Adopt plan through "+s.year+"  →";
    $("pass").onclick=()=>act({type:"adopt",ticket:v.ticket},"#heading");
  } else {
    $("end").innerHTML=`<div class="stack"><div class="endcard"><h3>Final handover · ${s.year}</h3>
      <p>Unmet food totaled <strong>${s.foodGap}</strong> units. Households went without <strong>${s.powerGap}</strong> units of power.
      The delta burned <strong>${s.carbon}</strong> gas units.</p></div>
      <p>${s.land.marsh} mature marsh plots remain. The next council inherits ${s.metal} ready metal, ${s.scrap} scrap and ${s.ore} ore.
      ${s.wind.length?"The next turbine retires in "+s.wind[0]+".":"The wind fleet has retired."}</p>
      <button id="again">Plan a different future ↗</button></div>`;
    $("again").onclick=restart;
    $("legacy").open=true;
  }
  $("period").textContent=a.year+" → "+s.year;
  $("outlook").textContent=done?"Final five years":"Five-year outlook";
  $("preview").innerHTML=table(["Across five years","Units"],[
    ["Food shortfall",v.food],["Household power shortfall",v.power],[s.climate?"Local gas burned":"Carbon released",v.burned]])+
    table(["Inheritance",a.year,s.year],[
      ["Ready metal / scrap",a.metal+" / "+a.scrap,s.metal+" / "+s.scrap],
      ["Ore / gas left",a.ore+" / "+a.gas,s.ore+" / "+s.gas],
      ["Mature marsh",a.land.marsh,s.land.marsh],["Support / 100",a.support,s.support],
      ...(s.climate?[["Atmospheric CO₂",ppm(a.climate),ppm(s.climate)],["Surface anomaly",temperature(a.climate),temperature(s.climate)]]:[])]);
  $("climate").textContent=s.climate?`Next year’s heat reduces river flow by ${v.pressure} and adds ${v.pressure} to cooling demand. Each local gas unit represents 200 MtC across the hypothetical sector.`:"";
  $("whyNow").textContent=v.warning;
  $("options").hidden=!v.showOptions;
  $("options").textContent="Next council · "+v.options+" affordable project bundles. "+
    (v.opened.length?"New compared with continuing current policy — "+v.opened.join(", ")+". ":"")+
    (v.closed.length?"No longer affordable — "+v.closed.join(" "):"");
  const y=v.highlight;
  $("oneYear").textContent=`In ${y.year}, the river supplied ${y.river} units after seasonal stress (${y.drought}) and heat (${y.warming}). The mill took ${y.millWater} water and ${y.millPower} power. Water could support ${y.irrigable} fields. The grid powered ${y.farms}. Crops yielded ${v.crop} food and fisheries added ${v.fish}.`;
  $("why").innerHTML=annual(v.years);
  $("projection").textContent=done?"Review the adopted plans":"What does this plan leave behind in "+f.year+"?";
  $("legacyText").textContent=`${done?"Final outcome":"Projection with this policy and no further projects"} · ${f.year}. The delta has ${f.land.marsh} marsh plots, ${f.gas} gas and ${f.support} support. Cumulative shortfalls reach ${f.foodGap} food and ${f.powerGap} household power. ${f.climate?ppm(f.climate)+" CO₂ · "+temperature(f.climate)+" surface anomaly. ":""}${scenario.weatherSeed===null?"Fixed seasons.":"Seeded weather."} Fictional teaching model.`;
  $("archive").innerHTML=v.archive.length?v.archive.map(h=>`<details><summary>${h.year} · ${h.projects||"No investment"} · ${h.votes} votes at handover</summary><p>${h.policy.mill} · Gas cap ${h.policy.cap} · ${h.policy.first} first · Food gap ${h.food} · Household gap ${h.power}</p>${annual(h.years)}</details>`).join(""):"No plan has been adopted yet.";
}
$("pathway").onchange=()=>{
  const fixed=$("pathway").value==="legacy";
  $("finish").disabled=$("weather").disabled=fixed;
  if(fixed) { $("finish").value="2055"; $("weather").value=""; }
};
$("campaign").onsubmit=e=>{
  e.preventDefault();
  if(!confirm("Start a new campaign and replace the saved history?"))return;
  $("settings").open=false;
  act({type:"restart",scenario:{pathway:$("pathway").value,horizon:Number($("finish").value),weatherSeed:$("weather").value===""?null:$("weather").valueAsNumber}},"#heading");
};
$("undo").onclick=()=>act({type:"undo"},"#heading");
for(const id of ["mill","first","cap"]) $(id).onchange=()=>act({type:"policy",policy:{
  mill:$("mill").value,cap:Number($("cap").value),first:$("first").value
}},"#"+id);
const act = connect("delta",render);
