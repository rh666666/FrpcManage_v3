/**
 * 单色线性图标。
 *
 * 设计依据（Fluent / Windows 图标规范 + 光学尺寸实践）：
 * - 每个字形占据正方形字面框，笔画为单线、圆头圆角，几何尽量简洁；
 * - 16px 与 24px 使用两套独立绘制的光学字稿，而不是把大图整体缩小——
 *   小尺寸会删掉多余细节、重新安排留白，避免线条粘连；
 * - 加粗笔画必须同时重画间隙，因此两套字稿分别定义 strokeWidth，
 *   不允许用 CSS 覆盖 stroke-width。
 *
 * 参考：
 * https://learn.microsoft.com/en-us/windows/apps/design/iconography/
 * https://icons.master.co/guide/optical-sizes
 * https://icons.master.co/guide/stroke-width
 */

export type IconName =
  | "plus"
  | "edit"
  | "trash"
  | "folder"
  | "chevron-up"
  | "chevron-down"
  | "activity"
  | "file"
  | "settings"
  | "close"
  | "close-circle"
  | "close-circle-filled"
  | "minimize"
  | "maximize"
  | "restore"
  | "play"
  | "rotate-cw"
  | "square"
  | "power"
  | "import"
  | "app-window";

interface IconProps {
  name: IconName;
  size?: number;
  className?: string;
  /** 标题栏按钮使用独立字稿：按 Windows 11 原生 12px 字形的占空比绘制 */
  variant?: "ui" | "caption";
}

interface FilledPart {
  d: string;
  fill?: string;
  stroke?: string;
  strokeWidth?: number;
}

type GlyphPart = string | FilledPart;
type Glyph = GlyphPart | readonly GlyphPart[];

interface OpticalMaster {
  viewBox: string;
  strokeWidth: number;
  glyphs: Partial<Record<IconName, Glyph>>;
}

/** 紧凑字稿：工具栏、标签页、托盘与窗口控件（≤16px）。 */
const COMPACT: OpticalMaster = {
  viewBox: "0 0 16 16",
  strokeWidth: 1.6,
  glyphs: {
    plus: "M8 3v10M3 8h10",
    edit: "M3.00 13.00 L5.90 12.79 L12.83 5.86 L10.14 3.17 L3.21 10.10 Z M11.63 7.06 L8.94 4.37",
    trash:
      "M3 4.2h10 M6.2 4.2V3a.8.8 0 0 1 .8-.8h2a.8.8 0 0 1 .8.8v1.2 M4.4 4.2v7.4a1.2 1.2 0 0 0 1.2 1.2h4.8a1.2 1.2 0 0 0 1.2-1.2V4.2",
    folder:
      "M3.8 3h2.4l1.3 1.5h4.7a1.3 1.3 0 0 1 1.3 1.3v6a1.3 1.3 0 0 1-1.3 1.3H3.8a1.3 1.3 0 0 1-1.3-1.3V4.3A1.3 1.3 0 0 1 3.8 3Z",
    "chevron-up": "m4 10 4-4 4 4",
    "chevron-down": "m4 6 4 4 4-4",
    activity:
      "M2 8h2.4l1.4-3.6a.8.8 0 0 1 1.5 0l2.3 7.2a.8.8 0 0 0 1.5 0L12.5 8H14",
    file: "M9 2.4H4.6A1.6 1.6 0 0 0 3 4v8.4a1.6 1.6 0 0 0 1.6 1.6h6.8A1.6 1.6 0 0 0 13 12.4V6.2L9 2.4Z M9 2.4v2.6a1.2 1.2 0 0 0 1.2 1.2H13",
    settings:
      "M5.70 4.02 A4.60 4.60 0 0 1 6.73 3.58 L6.82 1.91 A6.20 6.20 0 0 1 9.18 1.91 L9.27 3.58 A4.60 4.60 0 0 1 10.30 4.02 A4.60 4.60 0 0 1 11.20 4.69 L12.68 3.93 A6.20 6.20 0 0 1 13.86 5.98 L12.46 6.89 A4.60 4.60 0 0 1 12.60 8.00 A4.60 4.60 0 0 1 12.46 9.11 L13.86 10.02 A6.20 6.20 0 0 1 12.68 12.07 L11.20 11.31 A4.60 4.60 0 0 1 10.30 11.98 A4.60 4.60 0 0 1 9.27 12.42 L9.18 14.09 A6.20 6.20 0 0 1 6.82 14.09 L6.73 12.42 A4.60 4.60 0 0 1 5.70 11.98 A4.60 4.60 0 0 1 4.80 11.31 L3.32 12.07 A6.20 6.20 0 0 1 2.14 10.02 L3.54 9.11 A4.60 4.60 0 0 1 3.40 8.00 A4.60 4.60 0 0 1 3.54 6.89 L2.14 5.98 A6.20 6.20 0 0 1 3.32 3.93 L4.80 4.69 A4.60 4.60 0 0 1 5.70 4.02 Z M8.00 5.90 a2.10 2.10 0 1 0 0 4.20 a2.10 2.10 0 1 0 0 -4.20 Z",
    close: "m4.5 4.5 7 7m0-7-7 7",
    "close-circle": [
      "M8 2a6 6 0 1 0 0 12 6 6 0 0 0 0-12Z",
      "M6.2 6.2 9.8 9.8M9.8 6.2 6.2 9.8",
    ],
    "close-circle-filled": [
      { d: "M8 2a6 6 0 1 0 0 12 6 6 0 0 0 0-12Z", fill: "currentColor", stroke: "none" },
      { d: "M6.2 6.2 9.8 9.8M9.8 6.2 6.2 9.8", stroke: "var(--bg-inset)", fill: "none" },
    ],
    minimize: "M3.5 8h9",
    maximize:
      "M4.4 3.4h7.2a1 1 0 0 1 1 1v7.2a1 1 0 0 1-1 1H4.4a1 1 0 0 1-1-1V4.4a1 1 0 0 1 1-1Z",
    restore: [
      "M6 3.4h5.2a1 1 0 0 1 1 1v5.2",
      "M4.6 6.2h5.2a1 1 0 0 1 1 1v4.4a1 1 0 0 1-1 1H4.6a1 1 0 0 1-1-1V7.2a1 1 0 0 1 1-1Z",
    ],
    play: "M5.4 3.6c0-.8.9-1.3 1.6-.8l6.2 4.4c.7.5.7 1.5 0 2L7 13.6c-.7.5-1.6 0-1.6-.8V3.6Z",
    "rotate-cw":
      "M12.8 8a4.8 4.8 0 1 1-4.8-4.8c1.3 0 2.5.5 3.4 1.4l1.4 1.4 M12.8 3v2.8H10",
    square:
      "M4.4 3.4h7.2a1 1 0 0 1 1 1v7.2a1 1 0 0 1-1 1H4.4a1 1 0 0 1-1-1V4.4a1 1 0 0 1 1-1Z",
    power: "M8 2.8v4.6 M11.6 4.9a5 5 0 1 1-7.2 0",
    import: "M8 3v6.6 M5.4 7.2 8 9.8l2.6-2.6 M3 13h10",
    "app-window":
      "M3.4 3.4h9.2a1 1 0 0 1 1 1v7.2a1 1 0 0 1-1 1H3.4a1 1 0 0 1-1-1V4.4a1 1 0 0 1 1-1Z M2.4 6h11.2",
  },
};

/** 常规字稿：主按钮、导航与内容区（≥17px）。 */
const REGULAR: OpticalMaster = {
  viewBox: "0 0 24 24",
  strokeWidth: 2.25,
  glyphs: {
    plus: "M12 5v14M5 12h14",
    edit: "M4.50 19.50 L8.85 19.18 L19.24 8.79 L15.21 4.76 L4.82 15.15 Z M17.44 10.59 L13.41 6.56",
    trash:
      "M4 6.5h16 M9 6.5V5a1.5 1.5 0 0 1 1.5-1.5h3A1.5 1.5 0 0 1 15 5v1.5 M6.2 6.5v11.2a2 2 0 0 0 2 2h7.6a2 2 0 0 0 2-2V6.5",
    folder:
      "M4 5.5h4.6l2 2.2h8.2a2 2 0 0 1 2 2v7.6a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V7.5a2 2 0 0 1 2-2Z",
    "chevron-up": "m6 15 6-6 6 6",
    "chevron-down": "m6 9 6 6 6-6",
    activity: "M2.5 12h3.4l2.2-5.6 3.6 11.2 2.2-5.6h7.6",
    file: "M14 3H6.5A2.5 2.5 0 0 0 4 5.5v13A2.5 2.5 0 0 0 6.5 21h11a2.5 2.5 0 0 0 2.5-2.5V9L14 3Z M14 3v4a2 2 0 0 0 2 2h4",
    settings:
      "M8.50 5.94 A7.00 7.00 0 0 1 10.07 5.27 L10.21 2.77 A9.40 9.40 0 0 1 13.79 2.77 L13.93 5.27 A7.00 7.00 0 0 1 15.50 5.94 A7.00 7.00 0 0 1 16.86 6.96 L19.09 5.83 A9.40 9.40 0 0 1 20.89 8.94 L18.79 10.31 A7.00 7.00 0 0 1 19.00 12.00 A7.00 7.00 0 0 1 18.79 13.69 L20.89 15.06 A9.40 9.40 0 0 1 19.09 18.17 L16.86 17.04 A7.00 7.00 0 0 1 15.50 18.06 A7.00 7.00 0 0 1 13.93 18.73 L13.79 21.23 A9.40 9.40 0 0 1 10.21 21.23 L10.07 18.73 A7.00 7.00 0 0 1 8.50 18.06 A7.00 7.00 0 0 1 7.14 17.04 L4.91 18.17 A9.40 9.40 0 0 1 3.11 15.06 L5.21 13.69 A7.00 7.00 0 0 1 5.00 12.00 A7.00 7.00 0 0 1 5.21 10.31 L3.11 8.94 A9.40 9.40 0 0 1 4.91 5.83 L7.14 6.96 A7.00 7.00 0 0 1 8.50 5.94 Z M12.00 8.80 a3.20 3.20 0 1 0 0 6.40 a3.20 3.20 0 1 0 0 -6.40 Z",
    close: "M6 6l12 12M18 6 6 18",
    "close-circle": [
      "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18Z",
      "M9.2 9.2 14.8 14.8M14.8 9.2 9.2 14.8",
    ],
    "close-circle-filled": [
      { d: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18Z", fill: "currentColor", stroke: "none" },
      { d: "M9.2 9.2 14.8 14.8M14.8 9.2 9.2 14.8", stroke: "var(--bg-inset)", fill: "none" },
    ],
    minimize: "M4 12h16",
    maximize:
      "M7 5h10a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2Z",
    restore: [
      "M9.5 6h7.2a1.8 1.8 0 0 1 1.8 1.8v7.2",
      "M7.8 9.5h5.4a1.8 1.8 0 0 1 1.8 1.8v4.9a1.8 1.8 0 0 1-1.8 1.8H7.8a1.8 1.8 0 0 1-1.8-1.8v-4.9a1.8 1.8 0 0 1 1.8-1.8Z",
    ],
    play: "M8.5 5.6c0-1 1.1-1.6 2-.9l8.2 6.4c.8.6.8 1.8 0 2.4L10.5 19.9c-.9.7-2 0-2-1V5.6Z",
    "rotate-cw": "M19 12a7 7 0 1 1-7-7c1.9 0 3.7.7 5.1 2.1L19 10 M19 5v4h-4",
    square: "M7 5h10a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2Z",
    power: "M12 3.5v8 M17.9 7a8 8 0 1 1-11.8 0",
    import: "M12 3.5v10.5 M7.5 9.5 12 14l4.5-4.5 M4.5 19.5h15",
    "app-window":
      "M5 5h14a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2Z M3 9.5h18",
  },
};

/**
 * 标题栏字稿：16 单位画布、1.5 线宽，在 12px 下得到约 12/12/10px 的
 * 横杠/方框/叉号占空，贴近 Windows 11 原生按钮，而不是通用 UI 图标的缩小版。
 */
const CAPTION: OpticalMaster = {
  viewBox: "0 0 16 16",
  strokeWidth: 1.5,
  glyphs: {
    minimize: "M0.8 8h14.4",
    maximize:
      "M3 1.8h10a1.4 1.4 0 0 1 1.4 1.4v10a1.4 1.4 0 0 1-1.4 1.4H3a1.4 1.4 0 0 1-1.4-1.4V3.2a1.4 1.4 0 0 1 1.4-1.4Z",
    restore: [
      "M3.6 1.6h9.4a1.4 1.4 0 0 1 1.4 1.4v9.4",
      "M1.6 3.6h9.4a1.4 1.4 0 0 1 1.4 1.4v7.8a1.4 1.4 0 0 1-1.4 1.4H3a1.4 1.4 0 0 1-1.4-1.4V5a1.4 1.4 0 0 1 1.4-1.4Z",
    ],
    close: "M1.1 1.1 14.9 14.9M14.9 1.1 1.1 14.9",
  },
};

export default function Icon({ name, size = 16, className, variant = "ui" }: IconProps) {
  const master = variant === "caption" ? CAPTION : size <= 16 ? COMPACT : REGULAR;
  const glyph = master.glyphs[name] ?? (COMPACT.glyphs[name] as Glyph);
  const parts: readonly GlyphPart[] =
    typeof glyph === "string" || "d" in glyph ? [glyph] : glyph;

  return (
    <svg
      className={className}
      width={size}
      height={size}
      viewBox={master.viewBox}
      fill="none"
      stroke="currentColor"
      strokeWidth={master.strokeWidth}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      focusable="false"
    >
      {parts.map((part, i) =>
        typeof part === "string" ? (
          <path key={i} d={part} />
        ) : (
          <path
            key={i}
            d={part.d}
            fill={part.fill}
            stroke={part.stroke}
            strokeWidth={part.strokeWidth}
          />
        ),
      )}
    </svg>
  );
}
