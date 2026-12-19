import React from 'react';
import { formatTime } from '../format.js';

function StatTile({ label, value, unit, empty }) {
  const text = empty ? '—' : value;
  const showUnit = !empty && unit && !String(text).includes(':');
  return (
    <div className="stat-tile">
      <span className="stat-label">{label}</span>
      <span className={`stat-value${empty ? ' is-empty' : ''}`}>
        {text}
        {showUnit ? <span className="stat-unit">{unit}</span> : null}
      </span>
    </div>
  );
}

/** 最近成绩走势：纯 SVG 折线 + 面积渐变，不依赖图表库。 */
function TrendChart({ recent }) {
  const W = 420;
  const H = 154;
  const pad = { top: 14, right: 14, bottom: 24, left: 48 };
  const innerW = W - pad.left - pad.right;
  const innerH = H - pad.top - pad.bottom;
  const points = Array.isArray(recent) ? recent : [];

  if (points.length === 0) {
    return <div className="chart-empty">完成一次计时后，这里会画出你的成绩走势</div>;
  }

  const min = Math.min(...points);
  const max = Math.max(...points);
  let lo = min;
  let hi = max;
  if (min === max) {
    const spread = Math.max(min * 0.08, 200);
    lo = Math.max(0, min - spread);
    hi = max + spread;
  }
  const range = hi - lo || 1;
  const xAt = (i) => (points.length === 1 ? pad.left + innerW / 2 : pad.left + (i * innerW) / (points.length - 1));
  const yAt = (v) => pad.top + ((hi - v) / range) * innerH;
  const coords = points.map((v, i) => [xAt(i), yAt(v)]);
  const baseY = pad.top + innerH;
  const line = coords.map(([x, y], i) => `${i === 0 ? 'M' : 'L'}${x.toFixed(1)},${y.toFixed(1)}`).join(' ');
  const area = `${line} L${coords[coords.length - 1][0].toFixed(1)},${baseY} L${coords[0][0].toFixed(1)},${baseY} Z`;
  const ticks = [hi, (hi + lo) / 2, lo];
  const dotRadius = points.length > 16 ? 2.6 : 3.4;

  return (
    <svg
      className="trend-chart"
      viewBox={`0 0 ${W} ${H}`}
      role="img"
      aria-label={`最近 ${points.length} 次成绩走势折线图`}
    >
      <defs>
        <linearGradient id="trend-area" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stopColor="rgba(93,123,255,0.34)" />
          <stop offset="100%" stopColor="rgba(93,123,255,0.02)" />
        </linearGradient>
      </defs>

      {ticks.map((tick, i) => {
        const y = yAt(tick);
        return (
          <g key={i}>
            <line x1={pad.left} x2={W - pad.right} y1={y} y2={y} className="chart-grid-line" />
            <text x={pad.left - 8} y={y} textAnchor="end" dominantBaseline="middle" className="chart-tick">
              {(tick / 1000).toFixed(2)}
            </text>
          </g>
        );
      })}

      <path d={area} fill="url(#trend-area)" />
      <path d={line} className="chart-line" fill="none" />
      {coords.map(([x, y], i) => (
        <circle
          key={i}
          cx={x}
          cy={y}
          r={i === coords.length - 1 ? dotRadius + 0.8 : dotRadius}
          className={`chart-dot${i === coords.length - 1 ? ' chart-dot--last' : ''}`}
        />
      ))}

      {points.length > 1 ? (
        <>
          <text x={pad.left} y={H - 6} textAnchor="start" className="chart-axis-label">
            最早
          </text>
          <text x={W - pad.right} y={H - 6} textAnchor="end" className="chart-axis-label">
            最新
          </text>
        </>
      ) : (
        <text x={W / 2} y={H - 6} textAnchor="middle" className="chart-axis-label">
          目前仅 1 次成绩
        </text>
      )}
    </svg>
  );
}

/**
 * 统计面板：最佳 / ao5 / ao12 / ao50 / ao100 / 总次数 + 最近成绩折线图。
 */
export default function StatsPanel({ cube, stats }) {
  const s = stats || {};
  const recent = Array.isArray(s.recent) ? s.recent : [];
  return (
    <section className="glass stats-card" aria-label={`${cube} 成绩统计`}>
      <div className="card-head">
        <h2 className="card-title">
          <span className="eyebrow">STATS</span>
          {cube} 统计
        </h2>
        <span className="chip">{cube}</span>
      </div>

      <div className="stats-grid">
        <StatTile label="最佳成绩" value={formatTime(s.best_ms)} unit="s" empty={s.best_ms == null} />
        <StatTile label="ao5" value={formatTime(s.ao5)} unit="s" empty={s.ao5 == null} />
        <StatTile label="ao12" value={formatTime(s.ao12)} unit="s" empty={s.ao12 == null} />
        <StatTile label="ao50" value={formatTime(s.ao50)} unit="s" empty={s.ao50 == null} />
        <StatTile label="ao100" value={formatTime(s.ao100)} unit="s" empty={s.ao100 == null} />
        <StatTile label="总次数" value={String(s.count ?? 0)} unit="次" empty={false} />
      </div>

      <div className="chart-wrap">
        <div className="chart-head">
          <span className="chart-title">最近成绩走势</span>
          <span className="chart-sub">最近 {recent.length} 次</span>
        </div>
        <TrendChart recent={recent} />
      </div>
    </section>
  );
}
