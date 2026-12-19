import { useEffect, useRef } from 'react';
import { createPortal } from 'react-dom';
import { formatTime, formatWhen } from '../format.js';
import SolveDetailModal from './SolveDetailModal.jsx';

const TrashIcon = () => (
  <svg width="15" height="15" viewBox="0 0 24 24" fill="none" aria-hidden="true">
    <path
      d="M4 7h16M9 7V5a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v2M6 7l1 12a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2l1-12M10 11v6M14 11v6"
      stroke="currentColor"
      strokeWidth="1.9"
      strokeLinecap="round"
      strokeLinejoin="round"
    />
  </svg>
);

/**
 * 成绩列表：最新在前，支持单条删除、清空全部（带二次确认弹窗），
 * 点击单条成绩打开详情弹窗（完整打乱 + 单次 ao5/ao12/ao50/ao100）。
 */
export default function SolveList({
  cube,
  solves,
  onDelete,
  onClear,
  modalOpen,
  onModalOpenChange,
  detailSolve,
  onSelectSolve,
}) {
  const list = Array.isArray(solves) ? solves : [];
  const cancelRef = useRef(null);
  const clearBtnRef = useRef(null);
  const wasOpen = useRef(false);

  // 打开弹窗时聚焦「取消」，关闭后把焦点还给「清空全部」
  useEffect(() => {
    if (modalOpen) {
      wasOpen.current = true;
      if (cancelRef.current) cancelRef.current.focus();
    } else if (wasOpen.current) {
      wasOpen.current = false;
      if (clearBtnRef.current && !clearBtnRef.current.disabled) clearBtnRef.current.focus();
    }
  }, [modalOpen]);

  // 弹窗内按 Esc 取消；空格/回车留给按钮自身的原生激活，不再冒泡给计时器
  function handleDialogKeyDown(e) {
    if (e.key === 'Escape') {
      e.preventDefault();
      e.stopPropagation();
      onModalOpenChange(false);
    } else if (e.key === ' ' || e.key === 'Enter') {
      e.stopPropagation();
    }
  }

  return (
    <section className="glass solves-card" aria-label={`${cube} 成绩列表`}>
      <div className="card-head">
        <h2 className="card-title">
          <span className="eyebrow">SOLVES</span>
          成绩记录
          <span className="count-badge">{list.length}</span>
        </h2>
        <button
          ref={clearBtnRef}
          type="button"
          className="btn btn-danger-soft"
          onClick={() => onModalOpenChange(true)}
          disabled={list.length === 0 || modalOpen}
        >
          清空全部
        </button>
      </div>

      {list.length === 0 ? (
        <div className="solve-empty">
          还没有 {cube} 成绩。
          <br />
          按住空格预备，松开开始第一次计时吧。
        </div>
      ) : (
        <ol className="solve-list">
          {list.map((solve, idx) => {
            const attemptNo = list.length - idx;
            const timeText = formatTime(solve.time_ms);
            return (
              <li key={solve.id} className="solve-row">
                <button
                  type="button"
                  className="solve-open"
                  title="点击查看完整打乱与单次统计"
                  aria-label={`查看第 ${attemptNo} 次成绩详情`}
                  onClick={() => onSelectSolve(solve.id)}
                >
                  <span className="solve-index" title={`第 ${attemptNo} 次`}>
                    {attemptNo}
                  </span>
                  <span className="solve-time">
                    {timeText}
                    {!timeText.includes(':') ? <span className="solve-time-unit">s</span> : null}
                  </span>
                  <span className="solve-scramble">{solve.scramble}</span>
                  <span className="solve-when">{formatWhen(solve.created_at)}</span>
                </button>
                <button
                  type="button"
                  className="btn btn-ghost-icon solve-delete"
                  aria-label={`删除第 ${attemptNo} 次成绩`}
                  title="删除这条成绩"
                  onClick={() => onDelete(solve.id)}
                >
                  <TrashIcon />
                </button>
              </li>
            );
          })}
        </ol>
      )}

      {/* 单次成绩详情：点击列表某一条时弹出完整打乱与单次 aoN 统计 */}
      {detailSolve ? (
        <SolveDetailModal
          solves={list}
          solve={detailSolve}
          onClose={() => onSelectSolve(null)}
        />
      ) : null}

      {/* 弹窗挂到 body：玻璃卡片的 backdrop-filter 会让 fixed 定位相对卡片而不是视口 */}
      {modalOpen
        ? createPortal(
            <div
              className="modal-backdrop"
              onMouseDown={(e) => {
                if (e.target === e.currentTarget) onModalOpenChange(false);
              }}
            >
              <div
                className="modal"
                role="dialog"
                aria-modal="true"
                aria-labelledby="clear-modal-title"
                aria-describedby="clear-modal-desc"
                onKeyDown={handleDialogKeyDown}
              >
                <h3 id="clear-modal-title" className="modal-title">
                  清空 {cube} 的全部成绩？
                </h3>
                <p id="clear-modal-desc" className="modal-desc">
                  将删除当前魔方类型的 {list.length} 条成绩记录，删除后无法恢复。
                </p>
                <div className="modal-actions">
                  <button
                    ref={cancelRef}
                    type="button"
                    className="btn"
                    onClick={() => onModalOpenChange(false)}
                  >
                    取消
                  </button>
                  <button type="button" className="btn btn-danger-solid" onClick={onClear}>
                    确认清空
                  </button>
                </div>
              </div>
            </div>,
            document.body,
          )
        : null}
    </section>
  );
}
