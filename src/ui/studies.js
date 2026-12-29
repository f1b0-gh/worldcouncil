// The original rendered campaign stays in this tab while the Rust worker
// replays experiments. Study controls never submit a journal replacement.
function setupStudies({el,text,n,run,render,select,current,edition}) {
  const title="World "+edition;
  const water=edition==="v3";
  text("lessonEdition",title+" · Foundry Basin · 2050");
  el("seasonsV2").hidden=water;
  el("seasonsV3").hidden=!water;
  let saved, district, advice, returnYear, returnRegion, opener;
  const hints = new Set();
  let attempts = 0, checked = false, found = false;
  let basinPhase, choice, order, portChoice, selectingRenewal=false;
  const notes={version:4,edition,firstSource:null,playtest:location.hash==="#playtest",actions:[],omittedActions:0,firstGapGuess:null,gapAttempts:0,revealedYear:false,portVote:null,portRenewal:null,firstExplanation:null,firstProject:null,firstOrder:null,
    firstOrderUsedHint:false,basinAttempts:0};
  let usedHint=false;
  const hide = (ids,hidden) => ids.split(" ").forEach(id=>el(id).hidden=hidden);
  const position = () => {
    const {campaign,draft,done} = saved ?? current();
    return {campaign,draft:done ? null : draft};
  };
  function request(task,target) {
    if(task.type==="harbor" || task.type==="renewal")task.edition=edition;
    if (!saved) opener = document.activeElement?.id;
    const id = target ?? document.activeElement?.id;
    run({task},id && "#"+CSS.escape(id));
  }
  function display(result) {
    const {comparison,trial,river,atlas,renewal,portVote} = result;
    const brief=renewal?.phase==="brief";
    const exploring = !!(comparison || trial || river || atlas || renewal || portVote);
    const entering = exploring && !saved;
    if (entering) {
      saved=current();
      returnYear=el("year").value;
      returnRegion=el("region").value;
    }
    predict(false);
    hide("paths open switchCampaign exampleNote campaignNotes",exploring);
    hide("studyBar",!exploring);
    hide("pairLedger chooseSide",!comparison);
    hide("challenge",!comparison?.example);
    hide("board regionAccounts",!!(river || atlas || brief || portVote));
    hide("portVote",!portVote);
    if(exploring)el("inheritance").hidden=true;
    hide("renewalBrief",!brief);
    hide("renewalPanel",!renewal || brief);
    hide("plan",!!comparison?.example || !!renewal);
    hide("riverBox",!river);
    hide("atlasBox",!atlas);
    hide("backAtlas",!trial);
    text("saveTitle",exploring?"Your original campaign":"Explore a different future");
    if (!exploring) {
      selectingRenewal=false;
      basinPhase=null;
      return false;
    }
    el("outside").disabled=true;
    if (portVote) {
      selectingRenewal=true;
      text("edition",title);
      text("studyName",title+" · Foundry Basin · 2075");
      text("studyNote","Rising emissions · Fixed seasons · Your original campaign is safe.");
      const [built,held]=portVote.delivered;
      text("buildEffect","From 2050 to 2074 the Basin received "+n(built)+" kt of grain with the port and "+n(held)+" kt without it. So far, the extra capacity has made no difference.");
      el("heldEffect").hidden=!portVote.withoutPort;
      if(portVote.withoutPort)text("heldEffect","You held capacity. Without a port, the first shortage comes in "+portVote.withoutPort.firstGap+". Rewind and try the history where the Basin built in 2050.");
      text("renewOffer","The 2050 port expires in "+portVote.expiry+". You have "+n(portVote.capacity/1000)+" capacity. Renewal costs "+n(portVote.cost/1000)+" and uses this term’s project slot.");
      el(notes.playtest?"pilot":"studyBar").scrollIntoView({block:"start"});
      return true;
    }
    if (brief) {
      basinPhase="brief";
      text("edition",title);
      text("studyName",title+" · Foundry Basin · 2055");
      text("studyNote","Rising emissions · Fixed seasons · Your original campaign is safe.");
      text("portExpiry",renewal.expiry);
      text("basinCapacity",n(renewal.capacity/1000));
      text("renewPrice",n(renewal.renewCost/1000)+" capacity");
      text("restorePrice",n(renewal.restoreCost/1000)+" capacity"+(water?" · reserves 20 GL/year":""));
      el(notes.playtest?"pilot":"studyBar").scrollIntoView({block:"start"});
      return true;
    }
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
      if (selectingRenewal && c.example) {
        selectingRenewal=false;
        el("year").value=2075;
        el("region").value=1;
        el(notes.playtest?"pilot":"studyBar").scrollIntoView({block:"start"});
      }
      text("studyName",c.example?title+" · The 2075 renewal":"Plan comparison");
      text("studyNote",c.example?"Both councils built the Basin port in 2050. Only its 2075 renewal changes.":
        (c.editable?"Change the alternate draft or undo a council. Your pinned plan and original decisions stay intact.":"The pinned plan is read-only. Switch to Alternate to try a change.")+
        (c.decisions.length?" Different councils · "+c.decisions.join(", "):" The policies match."));
      if (renewal) basinResults(renewal,c);
      c.titles.forEach((v,i)=>{
        text("side"+i,v);
        el("side"+i).setAttribute("aria-pressed",String(i===c.side));
        el("side"+i).onclick=()=>{
          if(renewal) return basin(renewal.phase,i,"side"+i);
          request(c.example?{type:"harbor",phase:"review",side:i}:{type:"branch",side:i,pair:c.pair},"side"+i);
        };
      });
      if(c.example){
        text("prediction",portChoice?"You let the port expire.":"You renewed the port.");
        if(c.check) {
          attempts++;checked=true;
          if("source" in c.check){
            text("sourceFeedback",c.check.source?
              "Correct. The Highlands sent more grain. Some replaced Delta shipments and the rest covered the shortfall.":
              "Try again. Compare the incoming routes at the first gap. Which shipment grows with renewal?");
          } else {
          const feedback=[["year","first shortage"],["highlands","Highlands shipments"],["delta","Delta shipments"]].filter(([key])=>!c.check[key]).map(([,name])=>name);
          text("feedback",feedback.length?"Check "+feedback.join(", ")+".":"Correct. The Highlands sent 1,015 kt more. That replaced 797 kt from the Delta and covered 218 kt of unmet need.");
          }
          logHelp();
        }
      }
    }
    return !!(river||atlas);
  }
  el("exitStudy").onclick=()=>{
    const original=saved;
    if (basinPhase && location.hash==="#basin") history.replaceState(history.state,"",location.href.split("#")[0]);
    saved=district=advice=null;
    el("year").value=returnYear;
    el("region").value=returnRegion;
    render(original,true);
    el(["reveal","skipGuess"].includes(opener)?"exploreToggle":opener || "exploreToggle")?.focus();
  };
  el("pin").onclick=()=>request({type:"pin",position:position()},"side1");
  function predict(active) {
    el("predict").hidden=!active;
    document.querySelectorAll(".place").forEach(button=>button.inert=active);
  }
  el("exploreToggle").onclick=()=>{
    const menu=el("otherStudies");
    menu.hidden=!menu.hidden;
    el("exploreToggle").setAttribute("aria-expanded",String(!menu.hidden));
  };
  el("ports").onclick=()=>{
    predict(true);el("reveal").focus();
  };
  el("cancelPredict").onclick=()=>{predict(false);el("exploreToggle").focus();};
  for(const [side,id] of ["reveal","skipGuess"].entries())el(id).onclick=()=>{
    notes.portVote??=side?"hold":"build";
    request({type:"harbor",phase:"vote",side},"portVoteTitle");
  };
  for(const [side,id] of ["renewFreight","expireFreight"].entries())el(id).onclick=()=>{
    portChoice=side;
    notes.portRenewal??=side?"expire":"renew";
    checked=false;
    el("numbers").open=false;
    text("sourceFeedback","");
    for(const b of el("sources").children)b.setAttribute("aria-pressed","false");
    el("quiz").reset();el("hint").open=false;text("feedback","");logHelp();
    request({type:"harbor",phase:"review",side},"side"+side);
  };
  function logHelp(){
    text("helpLog","This tab only · Attempts "+attempts+" · Help used "+([...hints].join(", ")||"none"));
  }
  el("hint").ontoggle=()=>{if(el("hint").open){hints.add("route hint");logHelp();}};
  el("decisionYear").onclick=()=>select(2050);
  el("shipmentYear").onclick=()=>{hints.add("shipment year");logHelp();select(current().comparison.firstShipment);};
  el("shortageYear").onclick=()=>{hints.add("first gap");logHelp();select(current().comparison.summaries[1].firstGap);};
  el("droughtYear").onclick=()=>{el("region").value=1;select(2080);};
  for(const [id,source] of [["sourceDelta","delta"],["sourceHighlands","highlands"],["sourceStorage","storage"]]){
    el(id).onclick=()=>{
      notes.firstSource??={source,hints:[...hints]};
      for(const b of el("sources").children)b.setAttribute("aria-pressed",String(b.id===id));
      request({type:"harbor",phase:"review",side:current().comparison.side,answer:{source}},id);
    };
  }
  el("quiz").onsubmit=e=>{
    e.preventDefault();
    const answer={year:el("firstGap").valueAsNumber,highlands:el("highlands").valueAsNumber,delta:el("delta").valueAsNumber};
    notes.firstExplanation??={...answer,hints:[...hints]};
    request({type:"harbor",phase:"review",side:current().comparison.side,answer},"checkAnswer");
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
    const hiddenDates=(c.example && !checked) || (current().renewal && !found);
    el("pairedTotals").hidden=hiddenDates;
    text("pairedTotals",hiddenDates?"":dates.join("  /  ")+"  /  First change in food shipments · "+(c.firstShipment??"none"));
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

  // These choices select two complete Rust histories. No study writes to the journal.
  function basin(phase,side=0,target=phase==="brief"?"renewalHeading":"renewalPanel"){
    request({type:"renewal",phase,side},target);
  }
  el("tryBasin").onclick=el("basinLesson").onclick=el("retryBasin").onclick=()=>{
    usedHint=found=false;
    el("findGap").reset();
    text("yearFeedback","");
    for(const id of ["seasonStudy","debrief","basinHint"]) el(id).open=false;
    basin("brief");
  };
  for (const [i,id] of ["renewPort","restoreField"].entries()) el(id).onclick=()=>{
    choice=i;
    notes.firstProject??=id;
    basin("decision",i);
  };
  function revealYear() {
    found=true;
    const c=current().comparison;
    basinResults(current().renewal,c);
    el("region").value=1;
    select(c.summaries[1].firstGap);
    el("renewalPanel").focus({preventScroll:true});
  }
  el("showBasin").onclick=()=>{
    notes.revealedYear=usedHint=true;
    revealYear();
  };
  el("findGap").onsubmit=e=>{
    e.preventDefault();
    const guess=el("basinYear").valueAsNumber;
    notes.gapAttempts++;
    notes.firstGapGuess??=guess;
    if(guess===current().comparison.summaries[1].firstGap) return revealYear();
    text("yearFeedback","Check the Restore field column for the first positive shortfall. Look for stripes on the timeline.");
    el("region").value=1;
    select(guess);
  };
  el("basinHint").ontoggle=()=>{if(el("basinHint").open) usedHint=true;};
  for (const [i,id] of ["windFirst","portFirst"].entries()) el(id).onclick=()=>{
    order=i;
    if(!notes.firstOrder) {
      notes.firstOrder=id;
      notes.firstOrderUsedHint=usedHint;
    }
    notes.basinAttempts++;
    basin("review",i);
  };
  el("reorder").onclick=()=>basin("decision",1);
  el("inspectService").onclick=()=>{el("region").value=1;select(basinPhase==="decision"?2060:2076);};
  el("inspectRoutes").onclick=()=>{
    el("region").value=1;
    el("shortageYear").click();
    inspectLedger();
  };
  el("inspectFood").onclick=inspectLedger;
  function inspectLedger(){
    el("pairLedger").focus({preventScroll:true});
    el("pairLedger").scrollIntoView({block:"start"});
  }
  function basinResults(r,c){
    const review=r.phase==="review";
    const gapSide=review?(water?c.side:0):1;
    const gapYear=c.summaries[gapSide].firstGap;
    if(basinPhase!==r.phase || (water && review)){
      el("year").value=found?gapYear:2055;
      el("region").value=1;
      el(notes.playtest?"pilot":"studyBar").scrollIntoView({block:"start"});
    }
    basinPhase=r.phase;
    hide("findGap",found);
    hide("inspectGap basinFindings",!found);
    hide("orderChoice",review || !found);
    hide("orderResult",!review);
    text("studyName",title+" · Foundry Basin · Rising emissions");
    text("studyNote",review?
      "Both councils restored a field in 2055. Only the order of the port and wind projects changes.":
      "Only the 2055 Basin project changes. All fifteen council decisions are replayed with the same seasons.");
    text("basinStage",review?"3 of 3 · Handover":"2 of 3 · A second chance");
    if(review) text("orderLesson",water?
      "The earlier port protects the Basin in 2079. In 2099 irrigation competes with the field’s annual 20 GL reserve.":
      "Both orders preserve the field. The first harvest with the new works is in 2076. Compare shipments in 2079.");
    text("basinHeading",review?"Which order saves more grain?":found?"What did the field cost?":"Trace the shortage");
    text("basinVote",review?(order?"You put the port first.":"You put wind first."):
      (choice?"You restored the field.":"You renewed the port."));
    text("inspectService",review?"First service · 2076":"Port status · 2060");
    if (!found) {
      text("basinReading","");
      el("basinRows").replaceChildren();
      return;
    }
    text("basinLeft",c.titles[0]);
    text("basinRight",c.titles[1]);
    table("basinRows",[
      ["Food gap · kt",...c.summaries.map(s=>s.foodGap)],
      ["Power gap · GWh",...c.summaries.map(s=>s.powerGap)],
      ["Habitat / 300",...r.habitat],
      ["Carbon · MtC",...c.summaries.map(s=>s.emissionsTc/1e6)]
    ],c.side);
    const y=c.accounts[c.side].find(y=>y.year===gapYear).regions[1];
    const short=y.gap?n(y.gap)+" kt short":"needs met";
    el("basinReading").classList.toggle("warn",!!y.gap);
    text("basinReading",gapYear+" · "+c.titles[c.side]+" · "+short+". The Basin harvested "+n(y.harvest)+
      " kt and received "+n(y.incoming[0])+" from the Delta and "+n(y.incoming[2])+" from the Highlands. It needed "+n(y.need)+" kt.");
    text("inspectGap","Basin in "+gapYear);
    el("inspectGap").onclick=()=>{el("region").value=1;select(gapYear);};
  }
  function record(action,v) {
    if(notes.actions.length>=200) {notes.omittedActions++;return;}
    const adopted=action==="adopt";
    const term=adopted?v.briefing?.adopted:v.briefing?.draft;
    notes.actions.push({action,year:adopted?v.year-5:v.year,edition:v.edition,pathway:v.campaign.pathway,
      plan:adopted?v.campaign.plans.at(-1):v.draft,basin:term?.regions[1]});
  }
  el("saveNotes").onclick=el("saveCampaignNotes").onclick=()=>{
    const report={...notes,portAttempts:attempts,portHints:[...hints],reflection:el("reflection").value};
    const link=document.createElement("a");
    link.href=URL.createObjectURL(new Blob([JSON.stringify(report,null,2)+"\n"],{type:"application/json"}));
    link.download="worldcouncil-playtest.json";
    link.click();
    setTimeout(()=>URL.revokeObjectURL(link.href),1000);
  };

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
  return {original:()=>saved,display,ledger,edit,predict,record};
}
