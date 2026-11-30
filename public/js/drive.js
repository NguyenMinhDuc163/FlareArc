function update(id, loaded, total, state) {
  const row = document.querySelector(`[data-transfer-id="${CSS.escape(id)}"]`);
  if (!row) return;
  const pct = total > 0 ? Math.min(100, Math.round((loaded / total) * 100)) : 100;
  row.style.setProperty("--progress", `${pct}%`);
  row.dataset.state = state;
  const value = row.querySelector("[data-transfer-value]");
  if (value) value.textContent = `${pct}%`;
}

export function uploadBlob(file, url, headersJson, start, end, transferId, confirmed) {
  return new Promise((resolve, reject) => {
    const xhr = new XMLHttpRequest();
    xhr.open("PUT", url, true);
    xhr.timeout = 20 * 60 * 1000;
    const headers = JSON.parse(headersJson || "[]");
    for (const [name, value] of headers) xhr.setRequestHeader(name, value);
    xhr.upload.onprogress = event => {
      if (event.lengthComputable) update(transferId, confirmed + event.loaded, file.size, "uploading");
    };
    xhr.onerror = () => reject(new Error("network"));
    xhr.ontimeout = () => reject(new Error("timeout"));
    xhr.onabort = () => reject(new Error("canceled"));
    xhr.onload = () => {
      if (xhr.status >= 200 && xhr.status < 300) {
        update(transferId, Math.min(end, file.size), file.size, "uploading");
        resolve(xhr.getResponseHeader("ETag") || "");
      } else {
        reject(new Error(`http:${xhr.status}`));
      }
    };
    xhr.send(file.slice(start, end));
    window.__flarearcDriveTransfers ||= new Map();
    window.__flarearcDriveTransfers.set(transferId, xhr);
  });
}

export function cancelUpload(transferId) {
  window.__flarearcDriveTransfers?.get(transferId)?.abort();
  window.__flarearcDriveTransfers?.delete(transferId);
}
