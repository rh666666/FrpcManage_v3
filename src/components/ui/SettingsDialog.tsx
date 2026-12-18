import { useEffect, useRef, useState } from "preact/hooks";
import { open } from "@tauri-apps/plugin-dialog";
import type { ThemeId, CloseBehavior } from "../../types";
import { THEME_OPTIONS } from "../../lib/theme";
import Button from "./Button";
import Icon from "./Icon";
import Modal from "./Modal";
import Select, { type SelectOption } from "./Select";

interface SettingsDialogProps {
  frpcPath: string | null;
  theme: ThemeId;
  closeBehavior: CloseBehavior;
  onSaveFrpcPath: (path: string) => Promise<void>;
  onClearFrpcPath: () => Promise<void>;
  onThemeChange: (theme: ThemeId) => Promise<void>;
  onCloseBehaviorChange: (closeBehavior: CloseBehavior) => Promise<void>;
  onCancel: () => void;
}

const THEME_SELECT_OPTIONS: SelectOption<ThemeId>[] = THEME_OPTIONS.map((t) => ({
  value: t.id,
  label: t.label,
  desc: t.desc,
}));

const CLOSE_BEHAVIOR_OPTIONS: SelectOption<CloseBehavior>[] = [
  { value: "quit", label: "退出应用", desc: "结束 frpc 并退出" },
  { value: "tray", label: "最小化到托盘", desc: "隐藏窗口，frpc 继续运行" },
];

export default function SettingsDialog({
  frpcPath,
  theme,
  closeBehavior,
  onSaveFrpcPath,
  onClearFrpcPath,
  onThemeChange,
  onCloseBehaviorChange,
  onCancel,
}: SettingsDialogProps) {
  const [path, setPath] = useState(frpcPath ?? "");
  const [error, setError] = useState<string | null>(null);
  const [picking, setPicking] = useState(false);
  const [savingPath, setSavingPath] = useState(false);
  const [clearing, setClearing] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);
  const [themeBusy, setThemeBusy] = useState(false);
  const [closeBehaviorBusy, setCloseBehaviorBusy] = useState(false);
  const noticeTimer = useRef<number | null>(null);

  useEffect(() => {
    setPath(frpcPath ?? "");
  }, [frpcPath]);

  useEffect(
    () => () => {
      if (noticeTimer.current !== null) window.clearTimeout(noticeTimer.current);
    },
    [],
  );

  const clearNotice = () => {
    setNotice(null);
    if (noticeTimer.current !== null) {
      window.clearTimeout(noticeTimer.current);
      noticeTimer.current = null;
    }
  };

  const markNotice = (text: string) => {
    clearNotice();
    setNotice(text);
    noticeTimer.current = window.setTimeout(() => {
      setNotice(null);
      noticeTimer.current = null;
    }, 2000);
  };

  const trimmed = path.trim();

  const savePath = async (value: string) => {
    const next = value.trim();
    if (!next || savingPath) return;
    setSavingPath(true);
    setError(null);
    try {
      await onSaveFrpcPath(next);
      markNotice("路径已保存");
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setSavingPath(false);
    }
  };

  const clearPath = async () => {
    if (clearing) return;
    setClearing(true);
    setError(null);
    try {
      await onClearFrpcPath();
      setPath("");
      markNotice("路径已清除");
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setClearing(false);
    }
  };

  const browse = async () => {
    try {
      setPicking(true);
      setError(null);
      const result = await open({
        directory: false,
        multiple: false,
        title: "选择 frpc 可执行文件",
        filters:
          navigator.platform.toLowerCase().includes("win")
            ? [{ name: "frpc 可执行文件", extensions: ["exe"] }]
            : undefined,
      });
      if (typeof result === "string" && result) {
        setPath(result);
        clearNotice();
        await savePath(result);
      }
    } catch {
      setError("打开文件选择器失败");
    } finally {
      setPicking(false);
    }
  };

  const submitPath = async () => {
    if (!trimmed) {
      setError("请输入 frpc 路径");
      return;
    }
    await savePath(trimmed);
  };

  const selectTheme = async (id: ThemeId) => {
    if (id === theme || themeBusy) return;
    setThemeBusy(true);
    try {
      await onThemeChange(id);
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setThemeBusy(false);
    }
  };

  const selectCloseBehavior = async (id: CloseBehavior) => {
    if (id === closeBehavior || closeBehaviorBusy) return;
    setCloseBehaviorBusy(true);
    try {
      await onCloseBehaviorChange(id);
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setCloseBehaviorBusy(false);
    }
  };

  return (
    <Modal
      title="设置"
      onClose={onCancel}
      footer={
        <>
          <div className={`settings-status${notice ? " is-visible" : ""}`} role="status">
            {notice ?? ""}
          </div>
          <Button variant="primary" disabled={!trimmed || savingPath} onClick={submitPath}>
            {savingPath ? "保存中…" : "保存路径"}
          </Button>
        </>
      }
    >
      <div className="settings-section">
        <div className="settings-section-title">外观</div>
        <Select
          value={theme}
          options={THEME_SELECT_OPTIONS}
          disabled={themeBusy}
          title={THEME_SELECT_OPTIONS.find((t) => t.value === theme)?.desc}
          onChange={(id) => void selectTheme(id)}
        />
      </div>
      <div className="settings-section">
        <div className="settings-section-title">关闭窗口时</div>
        <Select
          value={closeBehavior}
          options={CLOSE_BEHAVIOR_OPTIONS}
          disabled={closeBehaviorBusy}
          title={CLOSE_BEHAVIOR_OPTIONS.find((opt) => opt.value === closeBehavior)?.desc}
          onChange={(id) => void selectCloseBehavior(id)}
        />
      </div>
      <div className="settings-section">
        <div className="settings-section-title">frpc 路径</div>
        <div className="frpc-path-row">
          <div className="path-input-wrap">
            <input
              className="field-input modal-input"
              value={path}
              placeholder="例如：C:\tools\frp\frpc.exe"
              onChange={(e) => {
                setPath((e.target as HTMLInputElement).value);
                setError(null);
                clearNotice();
              }}
              onKeyDown={(e) => {
                if (e.key === "Enter" && trimmed) void submitPath();
              }}
            />
            {trimmed && (
              <button
                type="button"
                className="path-clear"
                title="清除路径"
                aria-label="清除路径"
                disabled={clearing}
                onClick={() => void clearPath()}
              >
                <Icon name="close-circle-filled" size={14} />
              </button>
            )}
          </div>
          <Button onClick={browse} disabled={picking}>
            {picking ? "选择中…" : "浏览"}
          </Button>
        </div>
      </div>
      {error && <div className="modal-error">{error}</div>}
    </Modal>
  );
}
