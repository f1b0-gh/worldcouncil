// One outstanding message at a time. Rust owns the journal, revisions and draft.
function connect(game, render, experiment) {
  const byId = id => document.getElementById(id);
  const url = URL.createObjectURL(new Blob([byId("worker").textContent],{type:"text/javascript"}));
  const worker = new Worker(url);
  URL.revokeObjectURL(url);
  // Keep the original journal, retry and lock keys shared with earlier releases.
  const key = "waybearing.delta";
  const retryKey = key + ".inflight";
  let retry = null, storageWarning = "";
  const status = byId("status");
  const root = document.querySelector("main");
  const report = text => {status.textContent = text || storageWarning;status.hidden = !status.textContent;};
  let saved = null, busy = false, focus, ready = false, action;
  function opening() {
    if (game === "world") return experiment.open();
    if (game === "ecodyco") return {kind:game,experiment:experiment()};
    if (game === "delta") return {kind:"open",save:saved,retry};
    return {kind:"valley",seed:crypto.getRandomValues(new Uint32Array(1))[0]};
  }
  if (game === "delta") {
    try { saved = localStorage.getItem(key); retry = sessionStorage.getItem(retryKey); }
    catch { storageWarning = "Storage unavailable. Enable browser storage to adopt plans."; }
  }
  function send(request, target, wasm) {
    if (busy) return;
    action=ready && request.kind==="world" ? request.action?.type : null;
    busy = true;
    root.inert = true;
    document.querySelector("header").inert = true;
    focus = target;
    worker.postMessage({request,wasm});
  }
  const act = (event,target) => {
    if (game === "world" && event.task) return send({kind:"explore",task:event.task},target);
    if (game === "world") return send({kind:game,campaign:event.campaign,action:event.action},target);
    send(event ? {kind:game,event} : opening(),target);
  };
  const failed = message => {
    report(message);
    if (!ready && saved !== null) byId("discard").hidden=false;
  };
  worker.onmessage = async ({data}) => {
    if (data.write !== undefined) {
      const store = () => {
        if (localStorage.getItem(key) !== saved) return false;
        localStorage.setItem(key,data.write);
        saved = data.write;
        return true;
      };
      let committed = false;
      try {
        if (data.retry) sessionStorage.setItem(retryKey,data.retry);
        committed = navigator.locks ? await navigator.locks.request(key,store) : store();
      } catch { /* The engine receives a failed storage completion. */ }
      worker.postMessage({request:{kind:"finish",committed}});
      return;
    }
    busy = false;
    root.inert = false;
    document.querySelector("header").inert = false;
    if (game === "delta") {
      try { sessionStorage.removeItem(retryKey); } catch { /* Storage is disabled. */ }
    }
    if (game === "world" && !ready && data.error && experiment.recover()) {
      send(experiment.fresh());
      return;
    }
    if (data.error && retry) {
      retry = null;
      storageWarning = "An interrupted plan could not be restored. Check the latest saved council.";
      send(opening());
      return;
    }
    retry = null;
    if (data.error) { failed(data.error); return; }
    ready=true;
    report("");
    render(data.view,false,action);
    if (focus) document.querySelector(focus)?.focus({preventScroll:true});
  };
  worker.onerror = () => failed("The local simulation could not start. Reload the page to retry.");
  byId("discard").onclick = () => {
    if (!confirm("Permanently discard this unreadable save?")) return;
    if (game === "world") experiment.discard();
    else if (localStorage.getItem(key) === saved) localStorage.removeItem(key);
    location.reload();
  };
  send(opening(),null,byId("wasm").textContent);
  return act;
}
