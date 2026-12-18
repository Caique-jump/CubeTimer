/**
 * 3x3 / 2x2 切换。计时进行中或弹窗打开时禁用，避免误触。
 */
export default function CubeSwitcher({ cube, onChange, disabled }) {
  const options = ['3x3', '2x2'];
  return (
    <div className="segmented" role="group" aria-label="魔方类型">
      {options.map((value) => {
        const active = cube === value;
        return (
          <button
            key={value}
            type="button"
            className={`segmented-btn${active ? ' is-active' : ''}`}
            aria-pressed={active}
            disabled={disabled && !active}
            onClick={() => {
              if (!active) onChange(value);
            }}
          >
            {value}
          </button>
        );
      })}
    </div>
  );
}
