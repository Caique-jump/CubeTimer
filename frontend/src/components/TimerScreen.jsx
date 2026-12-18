import { useCallback, useEffect, useRef, useState } from 'react';
import { formatTime } from '../format.js';

const IDLE = 'idle';
const READY = 'ready';
const RUNNING = 'running';

function Hint({ phase, armed }) {
  if (!armed) {
    return <span className="timer-hint">打乱公式加载中，稍候即可开始…</span>;
  }
  if (phase === READY) {
    return (
      <span className="timer-hint timer-hint--ready">
        松开 <kbd className="kbd">空格</kbd> 立即开始计时
      </span>
    );
  }
  if (phase === RUNNING) {
    return (
      <span className="timer-hint timer-hint--running">
        计时中 · 按 <kbd className="kbd">空格</kbd> 停止
      </span>
    );
  }
  return (
    <span className="timer-hint">
      按住 <kbd className="kbd">空格</kbd> 预备，松开开始计时
    </span>
  );
}

/**
 * 计时大屏：
 * idle --空格按下--> ready（预备态，绿色）--空格松开--> running --再按空格--> idle 并回调保存。
 * 空格默认行为被拦截，输入框聚焦、弹窗打开、打乱未就绪时都不会触发计时。
 */
export default function TimerScreen({ armed, suspended, onSolve, onPhaseChange }) {
  const [phase, setPhase] = useState(IDLE);
  const [displayMs, setDisplayMs] = useState(0);

  const phaseRef = useRef(IDLE);
  const startRef = useRef(0);
  const rafRef = useRef(0);
  const armedRef = useRef(armed);
  const suspendedRef = useRef(suspended);
  const onSolveRef = useRef(onSolve);
  const onPhaseChangeRef = useRef(onPhaseChange);
  armedRef.current = armed;
  suspendedRef.current = suspended;
  onSolveRef.current = onSolve;
  onPhaseChangeRef.current = onPhaseChange;

  const setPhaseBoth = useCallback((next) => {
    phaseRef.current = next;
    setPhase(next);
    if (onPhaseChangeRef.current) onPhaseChangeRef.current(next);
  }, []);

  function tick() {
    setDisplayMs(Math.max(0, Math.round(performance.now() - startRef.current)));
    rafRef.current = requestAnimationFrame(tick);
  }

  function stopLoop() {
    if (rafRef.current) {
      cancelAnimationFrame(rafRef.current);
      rafRef.current = 0;
    }
  }

  function startRunning() {
    startRef.current = performance.now();
    setDisplayMs(0);
    setPhaseBoth(RUNNING);
    rafRef.current = requestAnimationFrame(tick);
  }

  function stopRunning() {
    const elapsed = Math.max(0, Math.round(performance.now() - startRef.current));
    stopLoop();
    setDisplayMs(elapsed);
    setPhaseBoth(IDLE);
    if (onSolveRef.current) onSolveRef.current(elapsed);
  }

  function cancelToIdle() {
    if (phaseRef.current === RUNNING) {
      stopRunning();
    } else if (phaseRef.current !== IDLE) {
      setPhaseBoth(IDLE);
    }
  }

  // 弹窗打开或打乱未就绪时不允许停留在预备/计时状态
  useEffect(() => {
    if ((suspended || !armed) && phaseRef.current !== IDLE) {
      cancelToIdle();
    }
  }, [suspended, armed]);

  // 全局空格监听（只挂载一次；依赖都走 ref，避免重复绑定）
  useEffect(() => {
    const isTypingTarget = (target) => {
      if (!target || !(target instanceof Element)) return false;
      const tag = target.tagName;
      return (
        tag === 'INPUT' ||
        tag === 'TEXTAREA' ||
        tag === 'SELECT' ||
        target.isContentEditable === true
      );
    };
    const isSpace = (e) => e.code === 'Space' || e.key === ' ';
    const hasModifier = (e) => e.ctrlKey || e.metaKey || e.altKey;

    function handleKeyDown(e) {
      if (!isSpace(e) || isTypingTarget(e.target)) return;
      e.preventDefault(); // 拦截空格默认滚动
      if (suspendedRef.current || !armedRef.current) return;
      if (e.repeat || hasModifier(e)) return;

      if (phaseRef.current === IDLE) {
        setDisplayMs(0);
        setPhaseBoth(READY);
      } else if (phaseRef.current === RUNNING) {
        stopRunning();
      }
    }

    function handleKeyUp(e) {
      if (!isSpace(e) || isTypingTarget(e.target)) return;
      e.preventDefault();
      if (hasModifier(e)) return;
      if (phaseRef.current !== READY) return;
      if (suspendedRef.current || !armedRef.current) {
        setPhaseBoth(IDLE);
        return;
      }
      startRunning();
    }

    function handleBlur() {
      if (phaseRef.current === READY) setPhaseBoth(IDLE);
      else if (phaseRef.current === RUNNING && document.hidden) cancelToIdle();
    }

    function handleVisibility() {
      // 预备态离开页面不算成绩；计时中切走则正常继续计时
      if (document.hidden && phaseRef.current === READY) setPhaseBoth(IDLE);
    }

    window.addEventListener('keydown', handleKeyDown);
    window.addEventListener('keyup', handleKeyUp);
    window.addEventListener('blur', handleBlur);
    document.addEventListener('visibilitychange', handleVisibility);
    return () => {
      window.removeEventListener('keydown', handleKeyDown);
      window.removeEventListener('keyup', handleKeyUp);
      window.removeEventListener('blur', handleBlur);
      document.removeEventListener('visibilitychange', handleVisibility);
      stopLoop();
    };
  }, []);

  const digits = formatTime(displayMs);

  return (
    <section
      className={`glass timer-card timer-card--${phase}`}
      aria-label="计时器"
    >
      <div className="timer-eyebrow">
        <span className={`status-dot status-dot--${phase}`} aria-hidden="true" />
        {phase === READY ? '预备' : phase === RUNNING ? '计时中' : '就绪'}
      </div>
      <div
        className="timer-digits"
        role="timer"
        aria-live="off"
        aria-label={`当前用时 ${digits} 秒`}
      >
        {digits}
      </div>
      <Hint phase={phase} armed={armed} />
    </section>
  );
}
