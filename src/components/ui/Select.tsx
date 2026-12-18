import { useEffect, useRef, useState } from "preact/hooks";
import Icon from "./Icon";

export interface SelectOption<T extends string> {
  value: T;
  label: string;
  desc?: string;
  title?: string;
}

interface SelectProps<T extends string> {
  value: T;
  options: readonly SelectOption<T>[];
  onChange: (value: T) => void;
  disabled?: boolean;
  title?: string;
}

/** 自绘下拉：原生 select 的弹层由系统绘制，无法跟随主题，因此用同主题列表替代。 */
export default function Select<T extends string>({
  value,
  options,
  onChange,
  disabled = false,
  title,
}: SelectProps<T>) {
  const [open, setOpen] = useState(false);
  const [active, setActive] = useState(0);
  const wrapRef = useRef<HTMLDivElement>(null);

  const selectedIndex = Math.max(
    0,
    options.findIndex((o) => o.value === value),
  );
  const selected = options[selectedIndex];

  useEffect(() => {
    if (!open) return;
    const onDown = (e: MouseEvent) => {
      if (e.target instanceof Node && wrapRef.current && !wrapRef.current.contains(e.target)) {
        setOpen(false);
      }
    };
    document.addEventListener("mousedown", onDown);
    return () => document.removeEventListener("mousedown", onDown);
  }, [open]);

  const choose = (index: number) => {
    const option = options[index];
    setOpen(false);
    if (option && option.value !== value) onChange(option.value);
  };

  const toggle = () => {
    if (disabled) return;
    setActive(selectedIndex);
    setOpen((v) => !v);
  };

  const onKeyDown = (e: KeyboardEvent) => {
    if (disabled) return;
    if (e.key === "Escape") {
      if (open) {
        e.preventDefault();
        // 弹窗在 Modal 内：自己处理 Esc，避免同时关掉设置窗口
        e.stopPropagation();
        setOpen(false);
      }
      return;
    }
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      const step = e.key === "ArrowDown" ? 1 : -1;
      if (!open) {
        setActive(selectedIndex);
        setOpen(true);
      } else if (options.length > 0) {
        setActive((i) => (i + step + options.length) % options.length);
      }
      return;
    }
    if (e.key === "Enter" || e.key === " ") {
      e.preventDefault();
      if (open) choose(active);
      else toggle();
      return;
    }
    if (e.key === "Tab") setOpen(false);
  };

  return (
    <div className={`select${disabled ? " is-disabled" : ""}`} ref={wrapRef}>
      <button
        type="button"
        className="select-trigger"
        data-combobox="true"
        aria-haspopup="listbox"
        aria-expanded={open}
        disabled={disabled}
        title={title ?? selected?.title ?? selected?.desc}
        onClick={toggle}
        onKeyDown={onKeyDown}
      >
        <span className="select-value">{selected?.label ?? ""}</span>
        <span className="select-chevron">
          <Icon name="chevron-down" size={14} />
        </span>
      </button>
      {open && (
        <div className="select-popup" role="listbox">
          {options.map((option, index) => (
            <button
              key={option.value}
              type="button"
              role="option"
              aria-selected={option.value === value}
              className={`select-option${option.value === value ? " is-selected" : ""}${
                index === active ? " is-active" : ""
              }`}
              title={option.title ?? option.desc}
              onMouseEnter={() => setActive(index)}
              onClick={() => choose(index)}
            >
              <span className="select-option-label">{option.label}</span>
              {option.desc && <span className="select-option-desc">{option.desc}</span>}
            </button>
          ))}
        </div>
      )}
    </div>
  );
}
