// Display the two five-year reports prepared by Rust. Only the map follows
// the inspection year. Changing a report never submits a plan.
function setupCouncil({el,text,n,label,current}) {
  const landTypes={farms:"Fields",habitat:"Habitat",restoring:"Recovering",wind:"Wind",open:"Open"};
  const parcels=Array.from({length:24},()=>{
    const tile=document.createElement("span");
    el("parcels").append(tile);
    return tile;
  });
  function inspectLand(y,i) {
    for(const [j,r] of y.regions.entries()) {
      el("dock"+j).style.display=r.port?"":"none";
      el("turbines"+j).querySelectorAll("use").forEach((mill,k)=>{
        mill.style.display=k<r.land.wind/1000?"":"none";
      });
    }
    const a=y.regions[i];
    let j=0;
    const legend=[];
    for(const [use,name] of Object.entries(landTypes)){
      const area=a.land[use];
      if(!area) continue;
      legend.push(name+" "+n(area));
      for(let k=0;k<area/1000;k++) {
        const tile=parcels[j++];
        if(tile.className===use)continue;
        tile.className=use;
        tile.title=name+" · 1,000 km²";
        tile.replaceChildren();
        if(use==="habitat" || use==="wind"){
          const svg=document.createElementNS("http://www.w3.org/2000/svg","svg");
          svg.setAttribute("viewBox","-15 -37 32 46");
          const icon=document.createElementNS(svg.namespaceURI,"use");
          icon.setAttribute("href",use==="wind"?"#mill":"#pine");
          icon.setAttribute("transform",use==="wind"?"translate(0 1)":"translate(0 -10) scale(1.7)");
          svg.append(icon);tile.append(svg);
        }
      }
    }
    text("portState",a.port?"Port in service":"No active port");
    text("landLegend",legend.join(" · ")+" km²");
  }
  function message(r,role,draft) {
    const losses=[];
    if(r.food) losses.push(n(r.food)+" kt of food");
    if(r.power) losses.push(n(r.power)+" GWh of power");
    if(losses.length) return "We "+(draft?"would be":"were")+" short of "+losses.join(" and ")+".";
    if(r.imports>r.exports) return "We "+(draft?"would receive ":"received ")+n(r.imports)+" kt of grain and "+(draft?"meet":"met")+" local needs.";
    if(r.exports) return "We "+(draft?"could send ":"sent ")+n(r.exports)+" kt of grain after meeting local needs.";
    return ["Our farms","Our households","Our communities"][role]+(draft?" would have enough food and power.":" had enough food and power.");
  }
  function show(draft){
    const v=current();
    const t=draft?v.briefing.draft:v.briefing.adopted;
    if(!t)return;
    const next=t.year+5;
    text("termTitle",(draft?"Draft":"Adopted")+" · "+t.year+"–"+(next-1));
    text("termStatus",draft?"Five-year preview. Adopt to put these choices into effect.":"Five-year results and the capacity inherited in "+next+".");
    el("reviewTerm").setAttribute("aria-pressed",String(!draft));
    el("previewTerm").setAttribute("aria-pressed",String(draft));
    t.regions.forEach((r,i)=>{
      const card=el("delegate"+i);
      card.classList.toggle("atRisk",!!(r.food||r.power||r.caretaker));
      card.querySelector("p").textContent=message(r,i,draft);
      card.querySelector("b").textContent="Support "+(r.priorSupport==null?"":r.priorSupport+" → ")+r.support+" · Capacity "+n(r.capacity/1000);
      card.querySelector(".legacy").textContent=r.due.length?
        "Due in "+(next+5)+" · "+r.due.map(p=>label[p][0]).join(", "):"";
      card.querySelector(".office").textContent=r.caretaker?
        r.severe+" years with severe food shortages. Caretaker from "+next+" to "+(next+4)+".":draft && v.mandates[i].caretaker?
        "Construction resumes in "+next+".":"";
    });
  }
  el("reviewTerm").onclick=()=>show(false);
  el("previewTerm").onclick=()=>show(true);
  el("showLegacy").onclick=()=>{
    el("inheritance").focus({preventScroll:true});
    el("inheritance").scrollIntoView({block:"start"});
  };
  function inheritance(v) {
    el("inheritance").hidden=!v.handover;
    if(!v.handover)return;
    text("legacyStatus",v.handover.adopted?"Final handover · 2100":"Draft handover · 2100");
    text("verdictSummary",v.handover.regions.filter(r=>r.verdict==="ready").length+" of 3 regions ready for the next council");
    const grid=el("legacyGrid");
    grid.replaceChildren();
    v.handover.regions.forEach((r,i)=>{
      const card=document.createElement("article");
      const add=(tag,copy)=>{
        const child=document.createElement(tag);
        child.textContent=copy;
        card.append(child);
      };
      add("h3",v.names[i]);
      add("strong",({ready:"Ready",fragile:"Fragile",rebuild:"Rebuild"})[r.verdict]);
      add("p",r.reason);
      add("p","Support "+r.support+"/100 · "+(r.caretaker?"Caretaker council":n(r.capacity/1000)+" capacity"));
      add("p",n(r.habitat)+" km² of mature habitat · "+n(r.grain)+" kt of grain");
      const stocks=document.createElement("details");
      const heading=document.createElement("summary");
      heading.textContent="Industrial reserves";
      stocks.append(heading,n(r.metal)+" kt of metal · "+n(r.timber)+" kt of timber · "+n(r.fuel)+" GWh of gas");
      card.append(stocks);
      const list=document.createElement("ul");
      for(const work of r.works){
        const li=document.createElement("li");
        li.textContent=label[work.project][0]+" · "+work.age+" years old · due "+work.expires;
        list.append(li);
      }
      if(list.children.length)card.append(list);
      else add("p","No council works remain in service.");
      grid.append(card);
    });
  }
  function display(v,action) {
    const active=!!v.briefing && !v.comparison && !v.trial;
    el("councilBrief").hidden=!active;
    el("showLegacy").hidden=!active || !v.handover;
    el("inheritance").hidden=true;
    if(!active)return;
    inheritance(v);
    el("reviewTerm").disabled=!v.briefing.adopted;
    el("previewTerm").hidden=!v.briefing.draft;
    show(!!v.briefing.draft && action!=="adopt");
  }
  return {display,inspectLand};
}
