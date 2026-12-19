import { useCallback, useEffect, useRef, useState } from 'react';
import * as api from './api.js';
import CubeSwitcher from './components/CubeSwitcher.jsx';
import ScramblePanel from './components/ScramblePanel.jsx';
import SolveList from './components/SolveList.jsx';
import StatsPanel from './components/StatsPanel.jsx';
import TimerScreen from './components/TimerScreen.jsx';

const EMPTY_STATS = {
  best_ms: null,
  ao5: null,
  ao12: null,
  ao50: null,
  ao100: null,
  count: 0,
  recent: [],
};

export default function App() {
  const [cube, setCube] = useState('3x3');
  const [phase, setPhase] = useState('idle'); // 计时器当前阶段：idle / ready / running
  const [modalOpen, setModalOpen] = useState(false);
  const [detailId, setDetailId] = useState(null); // 正在查看详情的成绩 id
  const [scrambleData, setScrambleData] = useState(null);
  const [scrambleLoading, setScrambleLoading] = useState(false);
  const [scrambleError, setScrambleError] = useState('');
  const [solves, setSolves] = useState([]);
  const [stats, setStats] = useState(EMPTY_STATS);
  const [toast, setToast] = useState('');

  const detailSolve = detailId == null ? null : solves.find((s) => s.id === detailId) || null;

  const cubeRef = useRef(cube);
  const scrambleRef = useRef('');
  const scrambleSeq = useRef(0);
  const dataSeq = useRef(0);

  useEffect(() => {
    scrambleRef.current = scrambleData ? scrambleData.scramble : '';
  }, [scrambleData]);

  // 提示条自动消失
  useEffect(() => {
    if (!toast) return undefined;
    const timer = setTimeout(() => setToast(''), 3600);
    return () => clearTimeout(timer);
  }, [toast]);

  const showToast = useCallback((message) => setToast(message), []);

  // 拉取当前规格的成绩列表与统计；用序号丢弃过期响应，避免旧数据覆盖新状态
  const refreshData = useCallback(
    async (target) => {
      const token = ++dataSeq.current;
      try {
        const [nextSolves, nextStats] = await Promise.all([
          api.fetchSolves(target),
          api.fetchStats(target),
        ]);
        if (token !== dataSeq.current || cubeRef.current !== target) return;
        setSolves(nextSolves);
        setStats(nextStats);
      } catch (err) {
        if (token === dataSeq.current && cubeRef.current === target) {
          showToast(`成绩数据刷新失败：${err.message}`);
        }
      }
    },
    [showToast],
  );

  // 生成新打乱；同样用序号丢弃过期响应
  const loadScramble = useCallback(async (target) => {
    const token = ++scrambleSeq.current;
    setScrambleLoading(true);
    setScrambleError('');
    setScrambleData(null);
    try {
      const data = await api.fetchScramble(target);
      if (token !== scrambleSeq.current || cubeRef.current !== target) return;
      setScrambleData(data);
    } catch (err) {
      if (token !== scrambleSeq.current || cubeRef.current !== target) return;
      setScrambleError(err.message || '未知错误');
    } finally {
      if (token === scrambleSeq.current && cubeRef.current === target) {
        setScrambleLoading(false);
      }
    }
  }, []);

  // 切换魔方类型：清空展示并重新拉取该规格的打乱、成绩、统计
  useEffect(() => {
    cubeRef.current = cube;
    setSolves([]);
    setStats(EMPTY_STATS);
    setScrambleData(null);
    setScrambleError('');
    setToast('');
    setDetailId(null);
    refreshData(cube);
    loadScramble(cube);
  }, [cube, refreshData, loadScramble]);

  // 停表后：保存成绩 → 刷新列表与统计 → 生成新打乱
  const handleSolve = useCallback(
    async (timeMs) => {
      const target = cubeRef.current;
      const scramble = scrambleRef.current;
      if (!scramble) {
        showToast('打乱公式尚未就绪，本次成绩未保存');
        return;
      }
      try {
        await api.createSolve({ cube: target, time_ms: timeMs, scramble });
      } catch (err) {
        showToast(`成绩保存失败：${err.message}`);
      }
      if (cubeRef.current !== target) return;
      await refreshData(target);
      if (cubeRef.current !== target) return;
      await loadScramble(target);
    },
    [refreshData, loadScramble, showToast],
  );

  const handleDelete = useCallback(
    async (id) => {
      const target = cubeRef.current;
      try {
        await api.deleteSolve(id);
      } catch (err) {
        showToast(`删除失败：${err.message}`);
      }
      await refreshData(target);
    },
    [refreshData, showToast],
  );

  const handleClear = useCallback(async () => {
    const target = cubeRef.current;
    setModalOpen(false);
    setDetailId(null);
    try {
      await api.clearSolves(target);
    } catch (err) {
      showToast(`清空失败：${err.message}`);
    }
    await refreshData(target);
  }, [refreshData, showToast]);

  const handleCubeChange = useCallback(
    (next) => {
      if (next === cubeRef.current || phase !== 'idle' || modalOpen || detailSolve) return;
      setCube(next);
    },
    [phase, modalOpen, detailSolve],
  );

  const handleRefreshScramble = useCallback(() => {
    if (phase !== 'idle') return;
    loadScramble(cubeRef.current);
  }, [phase, loadScramble]);

  return (
    <>
      <div className="aurora" aria-hidden="true">
        <span className="aurora-blob aurora-blob--a" />
        <span className="aurora-blob aurora-blob--b" />
        <span className="aurora-blob aurora-blob--c" />
      </div>

      <div className="app">
        <header className="topbar">
          <div className="brand">
            <div className="brand-mark" aria-hidden="true">
              <span />
              <span />
              <span />
              <span />
            </div>
            <div className="brand-text">
              <h1 className="brand-title">CubeTimer</h1>
              <p className="brand-sub">魔方计时器 · 成绩只保存在本机</p>
            </div>
          </div>
          <CubeSwitcher
            cube={cube}
            onChange={handleCubeChange}
            disabled={phase !== 'idle' || Boolean(detailSolve)}
          />
        </header>

        <main className="workspace">
          <div className="col col--stats">
            <StatsPanel cube={cube} stats={stats} />
            <SolveList
              cube={cube}
              solves={solves}
              onDelete={handleDelete}
              onClear={handleClear}
              modalOpen={modalOpen}
              onModalOpenChange={setModalOpen}
              detailSolve={detailSolve}
              onSelectSolve={setDetailId}
            />
          </div>

          <div className="col col--timer">
            <ScramblePanel
              cube={cube}
              data={scrambleData}
              loading={scrambleLoading}
              error={scrambleError}
              onRefresh={handleRefreshScramble}
              refreshDisabled={phase !== 'idle' || scrambleLoading}
            />
            <TimerScreen
              key={cube}
              cube={cube}
              armed={Boolean(scrambleData)}
              suspended={modalOpen || Boolean(detailSolve)}
              onSolve={handleSolve}
              onPhaseChange={setPhase}
            />
          </div>
        </main>
      </div>

      {toast ? (
        <div className="toast" role="status">
          {toast}
        </div>
      ) : null}
    </>
  );
}
