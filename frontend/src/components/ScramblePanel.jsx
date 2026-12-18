import React from 'react';

const RefreshIcon = () => (
  <svg width="15" height="15" viewBox="0 0 24 24" fill="none" aria-hidden="true">
    <path
      d="M20 11a8 8 0 1 0-2.34 6.34M20 4v7h-7"
      stroke="currentColor"
      strokeWidth="2.2"
      strokeLinecap="round"
      strokeLinejoin="round"
    />
  </svg>
);

// 展开图位置：U 在上；L F R B 在中间一行；D 在下。
// 后端 state 数组的面顺序固定为 U R F D L B。
const NET_CELLS = [
  { area: 'u', face: 0 },
  { area: 'l', face: 4 },
  { area: 'f', face: 2 },
  { area: 'r', face: 1 },
  { area: 'b', face: 5 },
  { area: 'd', face: 3 },
];

function CubeNet({ cube, state }) {
  const n = cube === '3x3' ? 3 : 2;
  const area = n * n;
  if (!Array.isArray(state) || state.length !== area * 6) return null;
  return (
    <div
      className={`cube-net${n === 2 ? ' cube-net--n2' : ''}`}
      role="img"
      aria-label={`${cube} 打乱后的六面展开图`}
    >
      {NET_CELLS.map(({ area: gridArea, face }) => {
        const stickers = state.slice(face * area, face * area + area);
        return (
          <div
            key={gridArea}
            className={`cube-face cube-face--n${n}`}
            style={{ gridArea }}
          >
            {stickers.map((color, i) => (
              <span key={i} className={`sticker sticker--${color}`} />
            ))}
          </div>
        );
      })}
    </div>
  );
}

/**
 * 打乱公式 + 六面展开图 + 「换一条打乱」按钮。
 */
export default function ScramblePanel({
  cube,
  data,
  loading,
  error,
  onRefresh,
  refreshDisabled,
}) {
  return (
    <section className="glass scramble-card" aria-label="打乱公式与魔方图案">
      <div className="card-head">
        <h2 className="card-title">
          <span className="eyebrow">SCRAMBLE</span>
          打乱公式
        </h2>
        <button
          type="button"
          className="btn btn-primary"
          onClick={onRefresh}
          disabled={refreshDisabled}
        >
          <RefreshIcon />
          换一条打乱
        </button>
      </div>

      {error ? (
        <div className="inline-error" role="alert">
          <span>打乱公式加载失败：{error}</span>
          <button
            type="button"
            className="btn btn-small"
            onClick={onRefresh}
            disabled={refreshDisabled}
          >
            重试
          </button>
        </div>
      ) : (
        <div className="scramble-body">
          <div className="scramble-formula-well">
            {data ? (
              <p className="scramble-formula">{data.scramble}</p>
            ) : (
              <p className="scramble-formula scramble-formula--loading">
                {loading ? '正在生成打乱…' : '—'}
              </p>
            )}
          </div>
          <div className="scramble-net-wrap">
            {data ? (
              <CubeNet cube={cube} state={data.state} />
            ) : (
              <div className="cube-net cube-net--placeholder" aria-hidden="true" />
            )}
            <span className="net-caption">{cube} 展开图</span>
          </div>
        </div>
      )}
    </section>
  );
}
