// The worker returns the complete Rust projection and the adopted journal.
// This adapter only edits form inputs, draws observations and transfers files.
(() => {
  const el = id => document.getElementById(id);
  const text = (id, value) => { el(id).textContent = value; };
  const n = value => value.toLocaleString("en-US", {maximumFractionDigits: 3});
  const label = {
    hold:["Hold capacity",""],
    canals:["Drip irrigation","Use less river water and power per hectare."],
    retrofit:["Cool buildings","Cut household electricity needs by a quarter."],
    seeds:["Hardier crops","Raise crop yield from 3 to 3.9 tonnes per hectare."],
    wind:["Coastal wind","Use 1,000 km² of open land for 4 TWh a year."],
    granary:["Grain reserves","Store up to 2,500 kt after trade. Each year 5% spoils."],
    port:["Freight port","Connect two ports to raise their food route limit to 3,000 kt."],
    restore:["Restore habitat","Rewild 1,000 km² of fields over five years."],
    expand:["Clear habitat","Add 1,000 km² of fields and release 100,000 tC."]
  };
  let view, link, jump = true;
  const pilot=location.hash==="#playtest";
  const waterTrial=new URLSearchParams(location.search).get("edition")==="v3";
  const edition=waterTrial?"v3":"v2";
  if(waterTrial){
    el("trialLabel").hidden=false;
    text("trialLabel",pilot?"World v3 · Water trial":"World v3 · Water trial · Separate save");
    text("waterTrial","Return to regular campaign");
    el("waterTrial").href=location.pathname;
    text("autosaveNote","This water trial has a separate local save. Download decisions to keep a copy of adopted plans.");
  }
  if(pilot) el("waterTrial").hidden=true;
  function promptTrial(v,first) {
    if(!pilot)return;
    el("pilot").hidden=false;
    el("tryBasin").hidden=false;
    el("autosaveNote").hidden=true;
    let task;
    if(v.renewal){
      task=v.renewal.phase==="review"?
        "3 / 3 · Would your choice work in different weather? Check the seasons, then open Keep playtest notes to write your answer and download it.":
        "3 / 3 · Choose freely in 2055. How much hunger can changing the order prevent?";
    } else if(v.comparison?.example || v.portVote || first) {
      task="1 / 3 · Choose what to build in 2050 and whether to renew in 2075. Explain the shipments, then return to your campaign.";
      el("tryBasin").hidden=true;
    } else if(v.campaign && !v.comparison && !v.trial){
      task=v.year===2025?
        "2 / 3 · Preview five years with no projects. Compare open and closed routes. Then adopt the closed plan with no projects.":
        v.year===2030?
        "2 / 3 · What changed in Foundry Basin? Find out whether it can build again at the next council.":
        "3 / 3 · Check whether the Basin can build. Then open Exercises & experiments and choose The 2055 Basin decision.";
    } else task="Your trial is paused. Return to your campaign to continue.";
    if(task!==el("pilotStep").textContent){
      text("pilotStep",task);
      if(!first)requestAnimationFrame(()=>el("pilot").scrollIntoView({block:"start"}));
    }
  }
  // Only persist Rust-accepted journals and drafts. Study views are temporary.
  const key = waterTrial?"worldcouncil.world.v3":"worldcouncil.world";
  let saved = null, blocked = false, dirty = false, revision = 0;
  function warn(message) {
    blocked = true;
    el("saving").className = "warn";
    text("saving",message+" Download decisions before leaving.");
  }
  window.addEventListener("beforeunload",event=>{
    if (dirty) { event.preventDefault(); event.returnValue=true; }
  });
  const storage = {
    fresh(){
      return {kind:"world",campaign:{edition,pathway:"steady",plans:[]}};
    },
    open(){
      if(pilot)return this.fresh();
      try {
        saved = localStorage.getItem(key);
        if (saved !== null) {
          if (saved.length>65536) throw Error();
          const {campaign,draft} = JSON.parse(saved);
          if (!campaign) throw Error();
          return {kind:"world",campaign,action:draft==null?null:{type:"preview",plan:draft}};
        }
      } catch {
        if (!storage.recover()) warn("Autosave unavailable.");
      }
      return this.fresh();
    },
    recover(){
      if (saved===null || blocked) return false;
      warn("Unreadable save preserved.");
      el("discard").hidden=false;
      return true;
    },
    discard(){
      if (localStorage.getItem(key)===saved) localStorage.removeItem(key);
    },
    persist({campaign,draft,done}){
      const value = JSON.stringify({campaign,draft:done?null:draft});
      const current = ++revision;
      dirty = true;
      if (blocked) return;
      const write = () => {
        if (blocked || current!==revision) return;
        if (localStorage.getItem(key)!==saved) return warn("Save changed in another tab.");
        if (value!==saved) localStorage.setItem(key,value);
        saved=value;
        dirty=false;
        text("saving","Saved in this browser");
      };
      try {
        if (navigator.locks) navigator.locks.request(key,write).catch(()=>warn("Autosave unavailable."));
        else write();
      } catch { warn("Autosave unavailable."); }
    }
  };
  const places = [...document.querySelectorAll(".place")];
  const sliders = ["gas","recycle","hydro"];
  const projectInputs = [];
  function setup() {
    view.termGaps.forEach((_,i)=>{
      const b=document.createElement("button");
      const start=2025+i*5;
      b.onclick=()=>select(start);
      el("termStrip").append(b);
    });
    view.names.forEach((name, i) => {
      places[i].querySelector("b").textContent = name;
      el("region").add(new Option(name,i));
      const div = document.createElement("div");
      div.className = "project";
      const field = document.createElement("select");
      field.id = "project" + i;
      const title = document.createElement("label");
      title.htmlFor = field.id;
      title.textContent = name;
      title.append(document.createElement("small"));
      const note = document.createElement("small");
      note.className = "explain";
      div.append(title,field,note);
      el("projects").append(div);
      for (const project of view.projects) field.add(new Option(label[project][0],project));
      projectInputs.push(field);
      places[i].onclick = () => { el("region").value = i; inspect(); };
    });
  }
  function drawRoutes(y) {
    const paths = el("routes");
    paths.replaceChildren();
    const points = [[172,129],[580,103],[485,293]];
    const deliveries = [];
    for (const [type,matrix] of Object.entries(y.transfer)) {
      matrix.forEach((row,i) => row.forEach((amount,j) => {
        if (!amount) return;
        const [x,y0] = points[i], [u,v] = points[j];
        const path = document.createElementNS("http://www.w3.org/2000/svg","path");
        const food = type === "food";
        const offset = food ? -42 : 42;
        path.setAttribute("d","M"+x+" "+y0+" Q"+((x+u)/2+offset)+" "+((y0+v)/2+offset)+" "+u+" "+v);
        path.setAttribute("fill","none");
        path.setAttribute("stroke",food?"#ffdb76":"#faf7de");
        path.setAttribute("stroke-width","4");
        path.setAttribute("stroke-dasharray",food?"9 6":"4 4");
        paths.append(path);
        const mid = path.getTotalLength()/2;
        const p = path.getPointAtLength(mid), next = path.getPointAtLength(mid+1);
        const arrow = document.createElementNS("http://www.w3.org/2000/svg","path");
        arrow.setAttribute("d","M-9-9 12 0-9 9Z");
        arrow.setAttribute("transform","translate("+p.x+" "+p.y+") rotate("+Math.atan2(next.y-p.y,next.x-p.x)*180/Math.PI+")");
        arrow.setAttribute("fill",food?"#ffdb76":"#faf7de");
        arrow.setAttribute("stroke","#104654");
        paths.append(arrow);
        deliveries.push(view.names[i]+" → "+view.names[j]+" · "+n(amount)+(food?" kt food":" GWh power"));
      }));
    }
    text("shipments",deliveries.join("  /  ") || "No shipments this year. Select a region to inspect its accounts.");
  }
  function inspect() {
    if (!view) return;
    const y = view.years.find(item => item.year === el("year").valueAsNumber);
    if (!y) return;
    const i = Number(el("region").value);
    const a = y.regions[i];
    if (view.comparison) studies.ledger(view.comparison, y.year, i);
    text("yearLabel",y.year);
    el("prevYear").disabled=y.year===2025;
    el("nextYear").disabled=y.year===2099;
    [...el("termStrip").children].forEach((button,k)=>{
      const start=2025+5*k;
      const gap=view.termGaps[k];
      button.classList.toggle("gap",gap);
      button.title=start+"–"+(start+4)+(gap?" · Includes shortages":" · Needs met");
      button.setAttribute("aria-label",button.title);
      button.setAttribute("aria-pressed",String(y.year>=start && y.year<start+5));
    });
    text("phase",y.year < view.year ? "Adopted" : y.year < view.year + 5 ? "Draft" : "Projection");
    text("population",n(y.population/1e6)+" M");
    text("emitted",n(y.emissions/1000)+" ktC");
    text("surface","+"+n(y.surface/1e6)+" °C");
    for (const [id,gap,unit] of [["food",y.foodGap," kt"],["power",y.powerGap," GWh"]]) {
      text(id,n(gap)+unit);
      el(id).className = gap ? "warn" : "good";
    }
    places.forEach((b,j) => {
      b.setAttribute("aria-pressed",String(i===j));
      const r = y.regions[j], note = b.querySelector("small");
      note.className = r.foodGap || r.powerGap ? "warn" : "";
      note.textContent = r.foodGap ? n(r.foodGap)+" kt short" : r.powerGap ? n(r.powerGap)+" GWh short" : "Needs met";
    });
    drawRoutes(y);
    councilPanel.inspectLand(y,i);
    text("regionTitle",view.names[i]+" · "+y.year);
    el("ledger").replaceChildren();
    for (const [key,value] of [
      ["Population",n(a.population/1e6)+" M"],["Food gap",n(a.foodGap)+" kt"],
      ["Power gap",n(a.powerGap)+" GWh"],["Irrigation",n(a.water)+" GL"],
      ["Habitat",a.habitat+" / 100"],["Support",a.support+" / 100"]
    ]) {
      const div = document.createElement("div");
      const k = document.createElement("span"), v = document.createElement("strong");
      k.textContent = key; v.textContent = value;
      div.append(k,v); el("ledger").append(div);
    }
    text("balance","Harvest reached "+n(a.food)+" kt against "+n(a.need)+" kt needed. Stores opened at "+
      n(a.stored)+" kt and closed at "+n(a.grain)+" kt after "+n(a.spoiled)+" kt of spoilage. Households received "+
      n(a.home)+" of "+n(a.demand)+" GWh. Farms used "+n(a.farmPower)+" GWh. The river carried "+n(a.river)+
      " GL, including "+n(a.ecological)+" GL reserved for ecosystems.");
    el("grid").replaceChildren();
    y.regions.forEach((r,j) => {
      const row = el("grid").insertRow(), header = document.createElement("th");
      header.textContent = view.names[j]; header.scope = "row"; row.append(header);
      for (const v of [r.food,r.need,r.grain,r.clean,r.hydro,r.gas,r.emissions]) row.insertCell().textContent=n(v);
    });
    text("production",view.names[i]+" delivered "+n(a.industry.housing/1000)+" of "+n(a.requested.housing/1000)+
      " housing units and "+n(a.industry.transit/1000)+" of "+n(a.requested.transit/1000)+" transit units. "+
      (a.limit==="none"?"All production orders fit.":"Limited "+a.limit+" constrained industry.")+
      " Reserves include "+n(a.metal)+" kt of metal, "+n(a.timber)+" kt of timber and "+n(a.fuel)+
      " GWh of gas equivalent. "+n(a.land.habitat)+" km² of habitat remain, with "+n(a.land.restoring)+" km² in recovery.");
    text("carbon","Global CO₂ reached "+n(y.ppm/1000)+" ppm. The regions emitted "+n(y.emissions)+
      " tC. After carrying fractions forward, the climate received "+n(y.sector)+" MtC from these regions and "+
      n(y.outside)+" MtC from the rest of the world. The next year inherits "+n(y.carry)+" tC in the regional account.");
    if(a.restoration) el("balance").append(" Restoring and restored habitat received "+n(a.restoration.used)+" of "+n(a.restoration.requested)+" GL reserved before irrigation.");
  }
  const sync = id => text(id+"Value",el(id).value+(id==="gas"?"":"%"));
  function render(result, returning = false, action) {
    promptTrial(result,!view);
    if (studies.display(result)) return;
    const first = !view;
    view = result;
    if (first) setup();
    councilPanel.display(view,action);
    const {campaign,draft,done,year,council,summary} = view;
    const modern = view.edition!=="world-v1";
    text("edition",view.edition.replace("world-","World "));
    text("waterRule",view.waterPerZone?
      "Restoration reserves "+view.waterPerZone+" GL per zone each year from this vote, before irrigation. The habitat flow bonus is capped at 100 GL.":
      "Each full 4,000 km² of mature habitat adds 100 GL of river flow each year.");
    if (first && saved===null && !blocked && ((!location.hash && !waterTrial) || pilot)) studies.predict(true);
    if (!first && !returning && !studies.original() && !view.comparison && !view.trial) {
      if (action) studies.record(action,view);
      if(!pilot)storage.persist(view);
    }
    if (first && saved!==null && !blocked) text("saving","Restored from this browser");
    el("assetPanel").hidden=el("policyCost").hidden=!modern;
    text("costRule",modern?"Projects cost 1 capacity, restoration 1.5 and renewals 0.5. Below 40 support, capacity is capped at 1 and grows by at most 0.12 a year.":"World v1 · Each project costs 1 capacity. Industry replenishes it over time.");
    text("policyCost","Annual support per region · +2 before losses, −1 for sharing, −2 for conservation. Selected cost "+view.supportCost+".");
    text("hunger",(modern?"Three years with at least 10% of food needs unmet in one term trigger a caretaker council. Local building pauses for five years. ":"")+"Shortages slow population growth. The model includes neither deaths nor migration.");
    el("assetDates").replaceChildren();
    el("outside").value = campaign.pathway;
    el("outside").disabled = !!campaign.plans.length || !!view.comparison || !!view.trial;
    el("outside").title = campaign.plans.length ? "Start a new campaign to change the pathway." : "";
    el("undo").disabled = !campaign.plans.length;
    el("undo").hidden = !!view.trial || (!!view.comparison && !view.comparison.editable);
    text("heading",done ? "Handover" : "Council plan");
    text("period",done ? "2100 · Final accounts" : year+"–"+(year+4)+" · One project per region");
    el("controls").hidden = el("pass").hidden = done;
    el("controls").inert = !!view.comparison && !view.comparison.editable;
    if (el("controls").inert) el("pass").hidden = true;
    if (view.comparison?.editable) text("heading","Alternate plan");
    projectInputs.forEach((input,i) => {
      const m = view.mandates[i];
      [...input.options].forEach((opt,j)=>{
        opt.disabled=!view.legal[i][j];
        const price=m.costs[j];
        opt.textContent=opt.value==="restore" && view.waterPerZone?
          "Restore · "+n(price/1000)+" · reserves "+view.waterPerZone+" GL/year":
          (price===500?"Renew · ":"")+label[opt.value][0]+(modern && price?" · "+n(price/1000):"");
      });
      input.value = draft.projects[i];
      input.previousElementSibling.querySelector("small").textContent=n(view.capacity[i]/1000)+" capacity";
      const hint = input.nextElementSibling;
      hint.textContent = label[input.value][1] || (view.legal[i].some((v,j)=>v && j) ? "" : "No available projects this term.");
      hint.classList.toggle("warn",modern && (m.caretaker || m.nextCaretaker));
      if (modern && !done) {
        const dates = m.expiry.map(([p,d])=>label[p][0]+" "+d);
        const row = document.createElement("p");
        row.textContent=view.names[i]+" · "+(dates.join(", ") || "No works due");
        el("assetDates").append(row);
        const expiring=m.expiry.filter(([,d])=>d===year+5).map(([p])=>label[p][0]);
        const end=view.years[year-2025+4].regions[i];
        const warning = m.caretaker?"Caretaker · building resumes in "+(year+5)+".":
          m.nextCaretaker?"Caretaker next term · construction suspended.":
          expiring.length?"Due in "+(year+5)+" · "+expiring.join(", ")+".":"";
        hint.textContent=[hint.textContent,warning,"Term end · "+end.support+" support · "+n(m.nextCapacity/1000)+" capacity"].filter(Boolean).join(" ");
      }
      hint.hidden = !hint.textContent;
    });
    el("trade").checked = draft.trade;
    el("sufficiency").checked = draft.sufficiency;
    el("gas").value = draft.energy.gasLimit;
    el("recycle").value = draft.energy.recyclePct;
    el("hydro").value = draft.energy.hydroPct;
    sliders.forEach(sync);
    const period = done ? summary : council;
    const subject = done ? "Across 75 years" : "Over the next five years";
    el("impact").classList.toggle("warn",!!period.firstGap);
    text("impact",subject+(period.firstGap ? ", shortages total "+n(period.foodGap)+" kt of food and "+
      n(period.powerGap)+" GWh of household power." : ", all three regions meet household power and food needs.")+
      " Food transfers total "+n(period.foodSent)+" kt.");
    text("pass","Adopt plan · "+year+" → "+(year+5));
    text("projection",(done ? "Final totals" : "Outlook to 2100 with this policy and no further projects")+
      " · "+(summary.firstGap ? "First gap in "+summary.firstGap : "No essential shortages")+
      " · "+n(summary.emissionsTc/1e6)+" MtC emitted by the regions.");
    const journal = studies.original()?.campaign ?? campaign;
    el("journal").replaceChildren();
    journal.plans.forEach((p,k) => {
      const item = document.createElement("li");
      item.textContent = (2025+k*5)+" · "+p.projects.map((project,i)=>view.names[i]+" — "+label[project][0]).join(", ")+
        " · "+(p.trade?"Trade":"Closed routes")+" · "+(p.sufficiency?"Conservation":"Standard demand")+
        " · "+p.energy.gasLimit+" TWh gas limit, "+p.energy.recyclePct+"% recovery, "+p.energy.hydroPct+"% hydro";
      el("journal").append(item);
    });
    if (link) URL.revokeObjectURL(link);
    const data = JSON.stringify({kind:"world",campaign:journal})+"\n";
    link = URL.createObjectURL(new Blob([data],{type:"application/json"}));
    el("save").href = link;
    el("save").download = "worldcouncil-"+(journal.edition??"v1")+".json";
    if (jump) el("year").value = done ? 2098 : year;
    jump=false;
    text("dry",campaign.weatherSeed==null ? "2098 drought" : "2098");
    inspect();
    if (first && location.hash==="#basin" && !blocked) el("basinLesson").click();
  }
  const councilPanel=setupCouncil({el,text,n,label,current:()=>view});
  const run = connect("world",render,storage);
  function draft() {
    return {projects:projectInputs.map(input=>input.value),trade:el("trade").checked,sufficiency:el("sufficiency").checked,
      energy:{gasLimit:el("gas").valueAsNumber,recyclePct:el("recycle").valueAsNumber,hydroPct:el("hydro").valueAsNumber}};
  }
  const submit = (action, campaign = view.campaign) => {
    if (view.comparison) return studies.edit(action);
    jump=action?.type!=="preview";
    run({campaign,action});
  };
  if(pilot)el("cancelPredict").addEventListener("click",()=>promptTrial(view,false));
  el("controls").onchange = () => submit({type:"preview",plan:draft()});
  for (const id of sliders) el(id).oninput = () => sync(id);
  el("outside").onchange = () => submit({type:"preview",plan:draft()},{...view.campaign,pathway:el("outside").value});
  el("pass").onclick = () => submit({type:"adopt",plan:draft()});
  el("undo").onclick = () => submit({type:"undo"});
  el("region").onchange=inspect;
  el("year").oninput=inspect;
  const select = year => {el("year").value=year;inspect();};
  const studies = setupStudies({el,text,n,run,render,select,current:()=>view,edition});
  el("prevYear").onclick=()=>select(el("year").valueAsNumber-1);
  el("nextYear").onclick=()=>select(el("year").valueAsNumber+1);
  el("dry").onclick=()=>select(2098);
  el("end").onclick=()=>select(2099);
  el("now").onclick=()=>select(view.done?2099:view.year);
  function switchRun(action,campaign) {
    if ((view.campaign.plans.length || (saved && !blocked)) && !confirm("Replace the current campaign and draft? Download adopted decisions first to keep them.")) return;
    submit(action,campaign);
    window.scrollTo(0,0);
  }
  el("reset").onclick=()=>switchRun(null,{edition,pathway:el("outside").value,plans:[]});
  for (const id of ["care","build"]) el(id).onclick=()=>switchRun({type:"example",pathway:el("outside").value,conserve:id==="care"});
  el("open").onclick=()=>el("file").click();
  el("file").onchange=async()=>{
    const file=el("file").files[0];
    if (!file) return;
    el("file").value="";
    try {
      if (file.size>65536) throw Error();
      const data=JSON.parse(await file.text());
      if (data?.kind!=="world" || !data.campaign) throw Error();
      if((data.campaign.edition==="v3")!==waterTrial){
        text("status",waterTrial?"Open the regular campaign to load a v1 or v2 file.":"Open the World v3 water trial to load this file.");
        el("status").hidden=false;
        return;
      }
      switchRun(null,data.campaign);
    } catch {
      text("status","Choose a worldcouncil decisions file under 64 KiB.");
      el("status").hidden=false;
    }
  };
})();
