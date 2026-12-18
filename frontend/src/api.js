// 与本地 Rust 后端通信的薄封装（同源相对路径，不访问任何外网）。

async function request(path, options) {
  let res;
  try {
    res = await fetch(path, options);
  } catch {
    throw new Error('无法连接本地服务');
  }
  if (!res.ok) {
    let message = `请求失败（${res.status}）`;
    try {
      const data = await res.json();
      if (data && data.error) message = data.error;
    } catch {
      // 响应体不是 JSON 时沿用默认提示
    }
    throw new Error(message);
  }
  if (res.status === 204) return null;
  return res.json();
}

export function fetchScramble(cube) {
  return request(`/api/scramble?cube=${encodeURIComponent(cube)}`);
}

export function fetchSolves(cube) {
  return request(`/api/solves?cube=${encodeURIComponent(cube)}`);
}

export function createSolve(payload) {
  return request('/api/solves', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(payload),
  });
}

export function deleteSolve(id) {
  return request(`/api/solves/${encodeURIComponent(id)}`, { method: 'DELETE' });
}

export function clearSolves(cube) {
  return request(`/api/solves?cube=${encodeURIComponent(cube)}`, { method: 'DELETE' });
}

export function fetchStats(cube) {
  return request(`/api/stats?cube=${encodeURIComponent(cube)}`);
}
