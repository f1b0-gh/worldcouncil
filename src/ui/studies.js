// The original rendered campaign stays in this tab while the Rust worker
// replays experiments. Study controls never submit a journal replacement.
function setupStudies({el,text,n,run,render,select,current}) {
  let saved, district, advice, returnYear, returnRegion, opener;
  let hints = new Set(), attempts = 0;
  const hide = (ids,hidden) => ids.split(" ").forEach(id=>el(id).hidden=hidden);
  const position = () => {
    const {campaign,draft,done} = saved ?? current();
    return {campaign,draft:done ? null : draft};
  };
  function request(task,target) {
    if (!saved) opener = document.activeElement?.id;
    const id = target ?? document.activeElement?.id;
    run({task},id && "#"+CSS.escape(id));
  }
  function display(result) {
    const {comparison,trial,river,atlas} = result;
    const exploring = !!(comparison || trial || river || atlas);
    const entering = exploring && !saved;
    if (entering) {
      saved=current();
      returnYear=el("year").value;
      returnRegion=el("region").value;
    }
    predict(false);
    hide("paths open switchCampaign exampleNote",exploring);
    hide("studyBar",!exploring);
    hide("pairLedger chooseSide",!comparison);
    hide("challenge",!comparison?.example);
    hide("board regionAccounts",!!(river || atlas));
    hide("plan",!!comparison?.example);
    hide("riverBox",!river);
    hide("atlasBox",!atlas);
    hide("backAtlas",!trial);
    text("saveTitle",exploring?"Your original campaign":"Explore a different future");
    if (!exploring) return false;
    el("outside").disabled=true;
    if (river) {
      district=river;
      text("studyName","River district · Your current outlook");
      text("studyNote","These works use residual water and separate salvage. Your three-region campaign stays unchanged.");
      if (entering) el("districtClock").value=returnYear;
      districtYear();
    } else if (atlas) {
      advice=atlas;
      text("studyName","Strategy atlas · "+el("outside").selectedOptions[0].textContent+" emissions");
      text("studyNote","Compare three public strategies from the 2025 opening. Inspect any trial without changing your campaign.");
      drawAtlas();
    } else if (trial) {
      text("studyName",trial.strategy+" · Weather seed "+trial.seed);
      text("studyNote","This trial uses its own fifteen decisions. Inspect any year in the map and regional accounts.");
      el("year").value=2098;
    } else {
      const c=comparison;
      if (entering && c.example) {
        el("year").value=2098;
        el("region").value=0;
      }
      text("studyName",c.example?"World v1 · 2050 freight ports":"Plan comparison");
      text("studyNote",c.example?"The only changed decision is whether all three regions build ports in 2050. The map shows the selected history.":
        (c.editable?"Change the alternate draft or undo a council. Your pinned plan and original decisions stay intact.":"The pinned plan is read-only. Switch to Alternate to try a change.")+
        (c.decisions.length?" Different councils · "+c.decisions.join(", "):" The policies match."));
      c.titles.forEach((v,i)=>{
        text("side"+i,v);
        el("side"+i).setAttribute("aria-pressed",String(i===c.side));
        el("side"+i).onclick=()=>request(c.example?{type:"ports",side:i}:{type:"branch",side:i,pair:c.pair},"side"+i);
      });
      if(c.example){
        text("prediction",el("guess").value==="skip"?"":"You predicted “"+el("guess").value+"”.");
        if(c.check) {
          attempts++;
          const feedback=[["year","first shortage"],["grain","stored grain"],["freight","imports"]].filter(([key])=>!c.check[key]).map(([,name])=>name);
          text("feedback",feedback.length?"Check "+feedback.join(", ")+".":"Correct. The stored grain accounts for most of the difference.");
          logHelp();
        }
      }
    }
    return !!(river||atlas);
  }
  el("exitStudy").onclick=()=>{
    const original=saved;
    saved=district=advice=null;
    el("year").value=returnYear;
    el("region").value=returnRegion;
    render(original,true);
    el(opener==="reveal"?"ports":opener)?.focus();
  };
  el("pin").onclick=()=>request({type:"pin",position:position()},"side1");
  function predict(active) {
    el("predict").hidden=!active;
    document.querySelectorAll(".place").forEach(button=>button.inert=active);
  }
  el("ports").onclick=()=>{predict(true);el("guess").focus();};
  el("cancelPredict").onclick=()=>{predict(false);el("ports").focus();};
  el("reveal").onclick=()=>{
    attempts=0; hints.clear();el("quiz").reset();el("hint").open=false;text("feedback","");logHelp();
    request({type:"ports",side:1},"side1");
  };
  function logHelp(){
    text("helpLog","This tab only · Attempts "+attempts+" · Help used "+([...hints].join(", ")||"none"));
  }
  el("hint").ontoggle=()=>{if(el("hint").open){hints.add("grain hint");logHelp();}};
  el("decisionYear").onclick=()=>select(2050);
  el("shipmentYear").onclick=()=>{hints.add("shipment year");logHelp();select(current().comparison.firstShipment);};
  el("shortageYear").onclick=()=>{hints.add("first gap");logHelp();select(current().comparison.summaries[1].firstGap);};
  el("droughtYear").onclick=()=>{el("region").value=0;select(2098);};
  el("quiz").onsubmit=e=>{
    e.preventDefault();
    request({type:"ports",side:current().comparison.side,answer:{year:el("firstGap").valueAsNumber,
      grain:el("reserve").valueAsNumber,freight:el("shipment").valueAsNumber}},"checkAnswer");
  };
  function edit(action){
    const c=current().comparison;
    if(c.editable) request({type:"branch",pair:c.pair,side:1,edit:action});
  }
  function table(id,rows,marked) {
    const body=el(id);
    body.replaceChildren();
    for(const [name,...cells] of rows){
      const row=body.insertRow(), label=document.createElement("th");
      label.textContent=name;label.scope="row";row.append(label);
      cells.forEach((value,i)=>{
        const cell=row.insertCell();
        cell.textContent=typeof value==="number"?n(value):value;
        if(i===marked)cell.className="marked";
      });
    }
  }
  function ledger(c,year,i) {
    const years=c.accounts.map(history=>history.find(y=>y.year===year));
    const accounts=years.map(y=>y.regions[i]);
    text("pairTitle",current().names[i]+" · "+year);
    years.forEach((y,k)=>text("col"+k,c.titles[k]+" · "+y.phase));
    const dates=c.summaries.map((s,k)=>c.titles[k]+" · first gap "+(s.firstGap??"none"));
    text("pairedTotals",dates.join("  /  ")+"  /  First change in food shipments · "+(c.firstShipment??"none"));
    table("supplyRows",[
      ["Harvest","harvest"],["Opening grain","stored"],["Spoilage","spoiled"],["Usable grain","usable"],
      ["Harvest eaten locally","local"],["Grain eaten locally","reserveUsed"],["Imports","imports"],["Exports","exports"],
      ["Closing grain","closing"],["Unstored surplus","surplus"],["Required","need"],["Shortfall","gap"]
    ].map(([label,key])=>[label,...accounts.map(a=>a[key])]),c.side);
    const routes=[];
    current().names.forEach((name,j)=>{
      if(j===i)return;
      for(const [direction,key] of [["From ","incoming"],["To ","outgoing"]]){
        routes.push([direction+name,...accounts.map(a=>a.limits[j]?n(a[key][j])+" / "+n(a.limits[j]):"Closed")]);
      }
    });
    table("routeRows",routes,c.side);
  }

  function runDistrict(id){
    request({type:"river",position:position(),policy:{start:Number(el("startWorks").value),
      maintenance:el("maintenance").value,shipments:el("shipSteel").checked,
      restore:el("restoreBank").checked,passage:el("passage").checked}},id);
  }
  el("river").onclick=()=>runDistrict("startWorks");
  el("riverForm").onchange=e=>runDistrict(e.target.id);
  el("distribution").onchange=el("districtClock").oninput=districtYear;
  const jumpTo=year=>{el("districtClock").value=year;districtYear();};
  el("wet").onclick=()=>jumpTo(district.wet);
  el("dryRiver").onclick=()=>jumpTo(district.dry);
  function districtYear(){
    const row=district.years.find(r=>r.year===el("districtClock").valueAsNumber);
    const {water:w,steel:s}=row;
    const index=Number(el("distribution").value), vote=row.votes[index];
    text("riverDate",row.year+" · "+(row.year<saved.year?"Adopted baseline":row.year<saved.year+5?"Draft baseline":"Projected baseline"));
    text("steelEvent",row.year+" · "+s.event+(s.due?" · "+(s.building?"Opens ":"Review ")+s.due:""));
    el("due").disabled=!s.due||s.due>2099;
    el("due").onclick=()=>jumpTo(s.due);
    text("upper",n(w.inflow)+" GL");
    text("upperText","Growers take "+n(w.intake)+" GL. The reservoir opens with "+n(w.opening)+", retains "+n(w.retained)+", releases "+n(w.released)+" and closes with "+n(w.closing)+" GL.");
    text("town",n(w.settlement)+" GL");
    text("townText",n(w.downstream)+" GL arrives. The settlement can draw up to 80 GL.");
    text("outlet",n(w.outlet)+" GL");
    text("bank","Habitat "+w.habitat+"/100 · "+(district.policy.restore?w.age+" years of restoration":"Unrestored")+" · "+(w.connected?"Connected":"Disconnected"));
    text("metalMoves","Sent "+s.sent+" t · Arrived "+s.arrived+" t · Recovered "+s.recovered+" t · Used "+s.committed+" t · Retired "+s.retired+" t");
    table("steelRows",[["Foundry yard",s.foundry],["In transit",s.transit],["Delta yard",s.yard],["Construction",s.building],["In service",s.installed],["Scrap",s.scrap]]);
    text("districtNote",vote.votes+" of 4 votes · "+row.services+" credits · "+row.work+" workdays");
    table("votes",["Households","Growers","Industry","Estuary"].map((name,i)=>[name,vote.benefits[i],vote.costs[i],vote.support[i]?"Yes":"No"]));
    table("maintenanceRows",district.comparisons.map(t=>[t.maintenance,t.first??"—",t.operating,t.metal,t.settlement,t.habitat,t.majorities[index]]));
  }

  function runAtlas(){
    request({type:"atlas",pathway:(saved??current()).campaign.pathway,priority:el("priority").value},"priority");
  }
  el("atlas").onclick=el("priority").onchange=runAtlas;
  el("backAtlas").onclick=()=>{render({atlas:advice});el("priority").focus();};
  function drawAtlas(){
    const units={food:" kt short",carbon:" tC",habitat:" habitat points",power:" GWh short"};
    const policies={technology:"Standard demand. Crops first, then irrigation, wind, grain, ports and retrofits.",
      sufficiency:"Lower waste and cooling. Irrigation, crops, retrofits, wind, grain and ports.",
      conservation:"Sufficiency plus two rounds of habitat restoration in every region."};
    text("atlasMethod","World v1 · "+advice.paired+" of "+advice.trials+" weather seeds were feasible for all three strategies. Each plan is fixed before the weather is drawn. Select a priority to reorder them.");
    el("advisers").replaceChildren();
    for(const t of advice.strategies){
      const article=document.createElement("article");
      const add=(tag,label)=>{const a=document.createElement(tag);a.textContent=label;article.append(a);return a;};
      if(t.best) {article.className="leader";add("span","Best mean · "+advice.priority).className="stamp";}
      add("h3",t.strategy);add("p",policies[t.strategy]);
      const m=t.mean;
      add("strong",t.gapTrials+(t.gapTrials===1?" trial":" trials")+" with shortages");
      add("p","Mean · "+n(m.foodMilliKt/1000)+" kt food gap · "+n(m.powerMwh/1000)+" GWh power gap · "+n(m.carbon)+" tC · "+n(m.habitat)+" habitat");
      add("small","Range · "+t.range.map(n).join(" to ")+units[advice.priority]+" · "+t.infeasible+" infeasible");
      const ex=t.counterexample;
      const inspect=(label,strategy,seed)=>{add("button",label).onclick=()=>request({type:"trial",pathway:advice.pathway,seed,strategy},"backAtlas");};
      if(ex){
        add("p",(ex.primary?"Counterexample":"Trade-off")+" · Seed "+ex.seed+" gives "+n(ex.value)+units[ex.metric]+" compared with "+n(ex.better)+units[ex.metric]+" under "+ex.alternative+".");
        inspect("See seed "+ex.seed,t.strategy,ex.seed);
        inspect("See "+ex.alternative,ex.alternative,ex.seed);
      }else add("p","No better alternative on these measures in the sample.");
      inspect("Worst trial · "+t.worstSeed,t.strategy,t.worstSeed);
      el("advisers").append(article);
    }
  }
  return {original:()=>saved,display,ledger,edit,predict};
}
