// 时间与数字的展示格式化工具。

/** 毫秒 → 计时文本：不足 1 分钟为 "12.34"，超过则为 "1:02.34"。 */
export function formatTime(ms) {
  if (ms == null || Number.isNaN(Number(ms))) return '—';
  const safe = Math.max(0, Number(ms));
  if (safe >= 60000) {
    const minutes = Math.floor(safe / 60000);
    const seconds = ((safe % 60000) / 1000).toFixed(2).padStart(5, '0');
    return `${minutes}:${seconds}`;
  }
  return (safe / 1000).toFixed(2);
}

/** 毫秒时间戳 → "MM-DD HH:mm"。 */
export function formatWhen(timestamp) {
  if (!timestamp) return '—';
  const d = new Date(timestamp);
  if (Number.isNaN(d.getTime())) return '—';
  const pad = (n) => String(n).padStart(2, '0');
  return `${pad(d.getMonth() + 1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}`;
}

/** 毫秒时间戳 → "YYYY-MM-DD HH:mm:ss"。 */
export function formatDateTime(timestamp) {
  if (!timestamp) return '—';
  const d = new Date(timestamp);
  if (Number.isNaN(d.getTime())) return '—';
  const pad = (n) => String(n).padStart(2, '0');
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}:${pad(d.getSeconds())}`;
}
