// The same bounded stdin/stdout protocol runs in a native terminal and WASI.
// No clock, entropy, filesystem or network imports are exposed to the module.
function invoke(module, request) {
  const input = new TextEncoder().encode(JSON.stringify(request) + "\n");
  const decoder = new TextDecoder();
  let cursor = 0, output = "";
  const memory = () => instance.exports.memory.buffer;
  const wasi = {
    environ_get() { return 0; },
    environ_sizes_get(n, size) {
      const view = new DataView(memory());
      view.setUint32(n, 0, true);
      view.setUint32(size, 0, true);
      return 0;
    },
    fd_read(fd, ptr, count, result) {
      if (fd !== 0) return 8;
      const view = new DataView(memory());
      const start = cursor;
      for (let i=0; i<count && cursor<input.length; i++,ptr+=8) {
        const to = view.getUint32(ptr, true);
        const length = Math.min(input.length-cursor, view.getUint32(ptr+4,true));
        new Uint8Array(memory(), to, length).set(input.subarray(cursor,cursor+length));
        cursor += length;
      }
      view.setUint32(result, cursor-start, true);
      return 0;
    },
    fd_write(fd, ptr, count, result) {
      if (fd !== 1 && fd !== 2) return 8;
      const view = new DataView(memory());
      let size = 0;
      for (let i=0; i<count; i++,ptr+=8) {
        const bytes = new Uint8Array(memory(),view.getUint32(ptr,true),view.getUint32(ptr+4,true));
        if (fd === 1) output += decoder.decode(bytes,{stream:true});
        size += bytes.length;
      }
      view.setUint32(result,size,true);
      return 0;
    },
    proc_exit(code) { throw new Error("Engine exited with code " + code); }
  };
  const instance = new WebAssembly.Instance(module,{wasi_snapshot_preview1:wasi});
  instance.exports._start();
  const reply = JSON.parse(output+decoder.decode());
  if (reply.error) throw new Error(reply.error);
  return reply;
}

let engine, state, pending;
onmessage = ({data}) => {
  try {
    if (data.wasm) {
      engine = new WebAssembly.Module(Uint8Array.from(atob(data.wasm), c => c.charCodeAt(0)));
    }
    const request = data.request;
    if (pending && request.kind !== "finish") throw new Error("A save is in progress.");
    if (request.kind === "finish") {
      request.pending = pending;
      pending = undefined;
    }
    if (request.event) request.state = state;
    const answer = invoke(engine,request);
    if (answer.pending) {
      pending = answer.pending;
      postMessage({write:answer.write, retry:answer.retry});
    } else {
      state = answer.state;
      postMessage({view:answer.view});
    }
  } catch (error) {
    postMessage({error:error.message});
  }
};
