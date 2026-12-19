import { useEffect, useRef } from 'react';
import { createPortal } from 'react-dom';
import { formatDateTime, formatTime } from '../format.js';

const CloseIcon = () => (
  <svg width="16" height="16" viewBox="0 0 24 24" fill="none" aria-hidden="true">
    <path
      d="M6 6l12 12M18 6L6 18"
      stroke="currentColor"
      strokeWidth="2.2"
      strokeLinecap="round"
    />
  </svg>
);

/**
 * 去掉一个最好和一个最差后取平均（毫秒，四舍五入）；窗口不足 3 条返回 null。
 * 与后端 stats::average_of_last 的算法保持一致。
 */
function trimmedAverage(windowTimes) {
  const n = windowTimes.length;
  if (n < 3) return null;
  const sorted = [...windowTimes].sort((a, b) => a - b);
  let sum = 0;
  for (let i = 1; i < n - 1; i += 1) sum += sorted[i];
  return Math.round(sum / (n - 2));
}

/**
 * 以列表第 idx 条（0 为最新）作为「最新一次」的 aoN：
 * 取该条及其更早的共 n 条成绩，不足 n 条返回 null。
 */
function aoAt(solvesNewestFirst, idx, n) {
  if (idx < 0 || idx + n > solvesNewestFirst.length) return null;
  const windowTimes = [];
  for (let k = 0; k < n; k += 1) windowTimes.push(solvesNewestFirst[idx + k].time_ms);
  return trimmedAverage(windowTimes);
}

function DetailStat({ label, ms }) {
  const empty = ms == null;
  return (
    <div className="detail-stat">
      <span className="detail-stat-label">{label}</span>
      <span className={`detail-stat-value${empty ? ' is-empty' : ''}`}>
        {empty ? '—' : `${formatTime(ms)}s`}
      </span>
    </div>
  );
}

/**
 * 单次成绩详情弹窗：完整打乱公式 + 以该次为最新一次的 ao5 / ao12 / ao50 / ao100。
 * 挂到 body，避免玻璃卡片的 backdrop-filter 影响 fixed 定位。
 */
export default function SolveDetailModal({ solves, solve, onClose }) {
  const closeRef = useRef(null);
  const list = Array.isArray(solves) ? solves : [];
  const idx = solve ? list.findIndex((s) => s.id === solve.id) : -1;
  const open = idx >= 0;
  const solveId = solve ? solve.id : null;

  // 打开时聚焦关闭按钮，Esc 由弹窗自身处理
  useEffect(() => {
    if (open && closeRef.current) closeRef.current.focus();
  }, [open, solveId]);

  if (!open) return null;

  const attemptNo = list.length - idx;
  const ao5 = aoAt(list, idx, 5);
  const ao12 = aoAt(list, idx, 12);
  const ao50 = aoAt(list, idx, 50);
  const ao100 = aoAt(list, idx, 100);

  function handleDialogKeyDown(e) {
    if (e.key === 'Escape') {
      e.preventDefault();
      e.stopPropagation();
      onClose();
    } else if (e.key === ' ' || e.key === 'Enter') {
      // 不让空格/回车冒泡到全局计时监听
      e.stopPropagation();
    }
  }

  return createPortal(
    <div
      className="modal-backdrop"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div
        className="modal solve-detail"
        role="dialog"
        aria-modal="true"
        aria-labelledby="solve-detail-title"
        onKeyDown={handleDialogKeyDown}
      >
        <div className="solve-detail-head">
          <div>
            <span className="eyebrow">DETAIL</span>
            <h3 id="solve-detail-title" className="modal-title">
              第 {attemptNo} 次还原
            </h3>
          </div>
          <button
            ref={closeRef}
            type="button"
            className="btn btn-ghost-icon"
            aria-label="关闭详情"
            title="关闭"
            onClick={onClose}
          >
            <CloseIcon />
          </button>
        </div>

        <div className="solve-detail-time">
          {formatTime(solve.time_ms)}
          {!formatTime(solve.time_ms).includes(':') ? (
            <span className="solve-detail-unit">s</span>
          ) : null}
        </div>

        <div className="solve-detail-field">
          <span className="detail-label">完整打乱公式</span>
          <p className="detail-scramble">{solve.scramble || '—'}</p>
        </div>

        <div className="solve-detail-field">
          <span className="detail-label">完成时间</span>
          <span className="detail-when">{formatDateTime(solve.created_at)}</span>
        </div>

        <div className="solve-detail-field">
          <span className="detail-label">单次统计（以本次为最新一次）</span>
          <div className="solve-detail-stats">
            <DetailStat label="ao5" ms={ao5} />
            <DetailStat label="ao12" ms={ao12} />
            <DetailStat label="ao50" ms={ao50} />
            <DetailStat label="ao100" ms={ao100} />
          </div>
        </div>

        <p className="solve-detail-note">
          每个 aoN 取本次及之前共 N 次成绩，去掉一个最好和一个最差后取平均；不足 N 次显示 —。
        </p>

        <div className="modal-actions">
          <button type="button" className="btn btn-primary" onClick={onClose}>
            关闭
          </button>
        </div>
      </div>
    </div>,
    document.body,
  );
}
