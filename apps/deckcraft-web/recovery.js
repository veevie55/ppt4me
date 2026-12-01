// Browser-local draft store. Payloads never leave IndexedDB unless the user downloads one.
(() => {
  const DB_NAME = "ppt4me-recovery";
  const STORE = "drafts";
  const MAX_DRAFTS = 50;
  const MAX_DRAFT_BYTES = 64 * 1024 * 1024;
  const MAX_TOTAL_BYTES = 256 * 1024 * 1024;

  function database() {
    return new Promise((resolve, reject) => {
      const request = indexedDB.open(DB_NAME, 1);
      request.onupgradeneeded = () => request.result.createObjectStore(STORE, { keyPath: "id" });
      request.onsuccess = () => resolve(request.result);
      request.onerror = () => reject(request.error || new Error("Could not open browser draft storage"));
    });
  }

  async function allRecords() {
    const db = await database();
    return new Promise((resolve, reject) => {
      const request = db.transaction(STORE, "readonly").objectStore(STORE).getAll();
      request.onsuccess = () => resolve(request.result || []);
      request.onerror = () => reject(request.error || new Error("Could not read browser drafts"));
    });
  }

  async function getRecord(id) {
    const db = await database();
    return new Promise((resolve, reject) => {
      const request = db.transaction(STORE, "readonly").objectStore(STORE).get(id);
      request.onsuccess = () => resolve(request.result || null);
      request.onerror = () => reject(request.error || new Error("Could not read browser draft"));
    });
  }

  async function writeRecord(record) {
    const db = await database();
    return new Promise((resolve, reject) => {
      const tx = db.transaction(STORE, "readwrite");
      tx.objectStore(STORE).put(record);
      tx.oncomplete = () => resolve();
      tx.onerror = () => reject(tx.error || new Error("Could not save browser draft"));
      tx.onabort = () => reject(tx.error || new Error("Browser draft save was cancelled"));
    });
  }

  async function remove(id) {
    const db = await database();
    return new Promise((resolve, reject) => {
      const tx = db.transaction(STORE, "readwrite");
      tx.objectStore(STORE).delete(id);
      tx.oncomplete = () => resolve();
      tx.onerror = () => reject(tx.error || new Error("Could not remove browser draft"));
    });
  }

  async function clear() {
    const db = await database();
    return new Promise((resolve, reject) => {
      const tx = db.transaction(STORE, "readwrite");
      tx.objectStore(STORE).clear();
      tx.oncomplete = () => resolve();
      tx.onerror = () => reject(tx.error || new Error("Could not clear browser drafts"));
    });
  }

  async function checksum(data) {
    const digest = await crypto.subtle.digest("SHA-256", data);
    return Array.from(new Uint8Array(digest), (byte) => byte.toString(16).padStart(2, "0")).join("");
  }

  async function save(id, name, input) {
    const bytes = input instanceof Uint8Array ? input : new Uint8Array(input);
    if (bytes.byteLength > MAX_DRAFT_BYTES) throw new Error("This browser draft is larger than 64 MiB");
    const current = bytes.slice().buffer;
    const old = await getRecord(id);
    const record = {
      id,
      name,
      updatedAt: Date.now(),
      current,
      currentHash: await checksum(current),
      previous: old ? old.current : null,
      previousHash: old ? old.currentHash : null,
    };
    let records = (await allRecords()).filter((item) => item.id !== id);
    records.sort((a, b) => a.updatedAt - b.updatedAt);
    const size = (item) => (item.current?.byteLength || 0) + (item.previous?.byteLength || 0);
    let total = records.reduce((sum, item) => sum + size(item), size(record));
    while ((records.length + 1 > MAX_DRAFTS || total > MAX_TOTAL_BYTES) && records.length) {
      const expired = records.shift();
      total -= size(expired);
      await remove(expired.id);
    }
    if (total > MAX_TOTAL_BYTES) record.previous = record.previousHash = null;
    await writeRecord(record);
  }

  async function read(id) {
    const record = await getRecord(id);
    if (!record) return null;
    if (record.current && await checksum(record.current) === record.currentHash) {
      return { id, name: record.name, bytes: record.current };
    }
    if (record.previous && await checksum(record.previous) === record.previousHash) {
      return { id, name: record.name, bytes: record.previous };
    }
    throw new Error("This browser draft failed its integrity check");
  }

  async function list(language) {
    const records = (await allRecords()).sort((a, b) => b.updatedAt - a.updatedAt);
    const locale = language === "th" ? "th-TH" : "en-US";
    const date = new Intl.DateTimeFormat(locale, { dateStyle: "medium", timeStyle: "short" });
    return records.map((item) => ({ id: item.id, name: item.name, saved: date.format(new Date(item.updatedAt)) }));
  }

  async function fragile() {
    try {
      return !navigator.storage || !(await navigator.storage.persisted());
    } catch (_) {
      return true;
    }
  }

  function download(name, input) {
    const bytes = input instanceof Uint8Array ? input : new Uint8Array(input);
    const url = URL.createObjectURL(new Blob([bytes], { type: "application/vnd.openxmlformats-officedocument.presentationml.presentation" }));
    const anchor = document.createElement("a");
    anchor.href = url;
    anchor.download = name;
    anchor.click();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
  }

  window.ppt4meRecovery = { list, save, read, remove, clear, fragile, download };
})();
