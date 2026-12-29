// The form describes a constant policy. The WASI engine returns all 75
// observations. A pinned comparison is a second, immutable result in this tab.
(() => {
  const el = id => document.getElementById(id);
  const set = (id, value) => { el(id).textContent = value; };
  const display = (n, digits = 3) => n.toLocaleString("en-US", { maximumFractionDigits: digits });
  const units = n => display(n / 1000);
  const degrees = n => display(n / 1e6, 4) + " °C";
  const experiment = () => ({
    pathway: el("path").value,
    economy: el("law").value,
    periods: [{ years: 75, policy: {
      gasLimit: el("gas").valueAsNumber,
      recyclePct: el("recycle").valueAsNumber,
      hydroPct: el("hydro").valueAsNumber
    }}]
  });
  const label = view => {
    const {pathway, economy, periods} = view.experiment;
    const p = periods[0].policy;
    return [economy === "solow" ? "Solow" : "Fixed orders",
      {rise:"Rising", steady:"Steady", decline:"Declining"}[pathway] + " emissions",
      "Gas limit " + p.gasLimit, p.recyclePct + "% recovery", p.hydroPct + "% hydro investment"].join(" · ");
  };
  const measures = {
    housing: [y => y.produced.housing / 1000, " units", y => y.request.housing / 1000],
    transit: [y => y.produced.transit / 1000, " units", y => y.request.transit / 1000],
    metal: [y => y.metal.end.high / 1000, " units"],
    hydro: [y => y.hydro.generated / 1000, " units"],
    sector: [y => y.weather.climate.sector, " MtC"],
    ppm: [y => y.weather.climate.milliPpm / 1000, " ppm"],
    surface: [y => y.weather.climate.surface / 1e6, " °C"],
    deep: [y => y.weather.climate.deep / 1e6, " °C"]
  };
  const chart = el("chart");
  let active, pinned, download;
  const left = 51, right = 9;
  const index = () => el("year").valueAsNumber - el("year").min;
  function plot() {
    if (!active) return;
    const width = chart.clientWidth, height = chart.clientHeight;
    const [measure, suffix, request] = measures[el("metric").value];
    const current = active.years.map(measure);
    const previous = pinned?.years.map(measure) || [];
    const orders = request ? active.years.map(request) : [];
    const values = current.concat(previous, orders);
    const min = Math.floor(Math.min(...values) * 10) / 10;
    const max = Math.max(min + .1, Math.ceil(Math.max(...values) * 10) / 10);
    const x = i => left + i * (width - left - right) / (current.length - 1);
    const y = v => 12 + (max - v) * (height - 38) / (max - min);
    const points = data => data.map((v, i) => x(i) + "," + y(v)).join(" ");
    const cursor = index();
    let svg = "";
    for (let i=0; i<=4; i++) {
      const value = min + (max-min)*i/4;
      svg += '<path d="M' + left + ' ' + y(value) + 'H' + (width-right) + '" stroke="#d7ddce"/>' +
        '<text x="44" y="' + (y(value)+4) + '" text-anchor="end">' + display(value,2) + '</text>';
    }
    for (const i of [0,25,50,74]) {
      svg += '<text x="' + x(i) + '" y="' + (height-4) + '" text-anchor="' + (i===74?"end":"middle") + '">' +
        active.years[i].weather.year + '</text>';
    }
    svg += '<polygon fill="#dcecd799" points="' + x(0) + ',' + y(min) + ' ' + points(current) + ' ' +
      x(current.length-1) + ',' + y(min) + '"/>';
    const line = (data, color, dash = "") => data.length ?
      '<polyline fill="none" stroke-width="2.5" stroke-linejoin="round" stroke="' + color +
      '" stroke-dasharray="' + dash + '" points="' + points(data) + '"/>' : "";
    svg += line(current, "#126957") + line(orders, "#7e867a", "5 5") + line(previous, "#ad491f","10 3");
    svg += '<path d="M' + x(cursor) + ' 8V' + y(min) + '" stroke="#123b36" stroke-dasharray="3 3"/>';
    for (const [v,color] of [[previous[cursor],"#ad491f"],[current[cursor],"#126957"]]) {
      if (v !== undefined) svg += '<circle cx="' + x(cursor) + '" cy="' + y(v) + '" r="5" fill="' + color + '" stroke="#fffef6" stroke-width="2"/>';
    }
    chart.innerHTML = '<g font-size="12" fill="#526a60">' + svg + '</g>';
    el("request").hidden = !request;
    el("comparison").hidden = !pinned;
    const value = v => display(v,4) + suffix;
    const title = el("metric").selectedOptions[0].textContent + " · " + value(current[cursor]) +
      (pinned ? " vs " + value(previous[cursor]) : "");
    set("headline", title);
    chart.setAttribute("aria-label", title + " in " + el("year").value + ". Use Inspect year to explore the series.");
  }
  function table(id, rows) {
    const body = el(id);
    body.replaceChildren();
    for (const [name,...values] of rows) {
      const row = body.insertRow();
      const header = document.createElement("th");
      header.scope = "row";
      header.textContent = name;
      row.append(header);
      for (const value of values) row.insertCell().textContent = value;
    }
  }
  function inspect() {
    if (!active) return;
    const year = active.years[index()];
    const {hydro:h, weather:w, request, produced} = year;
    const c = w.climate;
    set("selected", w.year);
    set("ledgerTitle","Accounts for " + w.year);
    set("finding",year.binding === "none"
      ? "All orders could be filled this year."
      : "Limited " + year.binding + " constrained production in " + w.year + ". Compare the orders and deliveries below.");
    el("metrics").replaceChildren();
    for (const [name,n] of [["Gas burned",units(year.gas.used)],["Sector emissions",display(c.sector)+" MtC"],
      ["Atmospheric CO₂",units(c.milliPpm)+" ppm"],["Surface warming", degrees(c.surface)]]) {
      const box = document.createElement("div");
      const key = document.createElement("span"), value = document.createElement("strong");
      key.textContent=name; value.textContent=n;
      box.append(key,value);
      el("metrics").append(box);
    }
    table("goods", [["Housing",units(request.housing),units(produced.housing)],
      ["Transit",units(request.transit),units(produced.transit)],
      ["Recovery",units(year.recyclingRequest),units(year.metal.recovered)]]);
    const stocks = [["Metal",year.metal],["Timber",year.timber],["Gas",year.gas]];
    table("stocks",stocks.map(([name,s]) => [name,units(s.extracted),units(s.used),units(s.end.high),units(s.end.ready),units(s.end.low)]));
    table("extraction",stocks.map(([name,s]) => [name,display(s.gapPpm/1e6,5),units(s.end.intensity),
      units(s.capacity),units(s.gross),units(s.loss),units(s.regenerated || s.recovered),units(s.end.capital)]));
    set("energy","Hydro generated " + units(h.generated) + " units and opened with " + units(h.stored) +
      " in storage. The grid used " + units(h.used) + " from hydro and " + units(year.gas.used) +
      " from gas. Recycling took " + units(year.recyclingPower) + " units of that power. Storage closed at " +
      units(h.remaining) + " after spilling " + units(h.spilled) + ".");
    set("carbon","Outside sources emitted " + display(c.outside) + " MtC. The sector added " + display(c.sector) +
      " MtC. Cumulative emissions reached " + display(c.emissions) + " MtC and the sink absorbed " + display(c.sink) + " MtC in total.");
    set("heat","CO₂ forcing reached " + display(w.co2ForcingUw/1e6) + " W/m². The deep ocean warmed to " +
      degrees(c.deep) + " above baseline. The opening surface anomaly set this year’s river pressure at " + h.pressure + ".");
    plot();
  }
  function render(view) {
    active = view;
    set("active","Current · " + label(view));
    el("pinned").hidden = !pinned;
    set("pinned",pinned ? "Pinned · " + label(pinned) : "");
    set("pin",pinned ? "Clear comparison" : "Pin this run");
    if (download) URL.revokeObjectURL(download);
    const replay = JSON.stringify({kind:"ecodyco",experiment:view.experiment});
    download = URL.createObjectURL(new Blob([replay + "\n"],{type:"application/json"}));
    el("download").href = download;
    inspect();
  }
  el("pin").onclick = () => {
    if (!active) return;
    pinned = pinned ? undefined : active;
    render(active);
  };
  el("metric").onchange = plot;
  el("year").oninput = inspect;
  chart.onclick = event => {
    const fraction = (event.clientX - chart.getBoundingClientRect().left - left) / (chart.clientWidth-left-right);
    const slider = el("year");
    slider.value = Math.round(Number(slider.min) + fraction * (slider.max-slider.min));
    inspect();
  };
  new ResizeObserver(plot).observe(chart);
  for (const id of ["gas","hydro","recycle"]) {
    const sync = () => set(id+"Value",el(id).value + (id === "gas" ? "" : "%"));
    el(id).oninput = sync;
    sync();
  }
  const run = connect("ecodyco",render,experiment);
  el("controls").onsubmit = event => { event.preventDefault(); run(null,"#simulate"); };
})();
