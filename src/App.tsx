import { useEffect, useState, type ReactNode } from "react";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import {
  AudioLines,
  Captions,
  FilePlus2,
  Film,
  FolderGit2,
  GitMerge,
  ListChecks,
  MonitorPlay,
  Moon,
  Scissors,
  Settings2,
  Sparkles,
  Sun,
  Wand2,
  X,
} from "lucide-react";

import { Button } from "./components/ui/button";
import { Separator } from "./components/ui/separator";
import { TooltipProvider } from "./components/ui/tooltip";
import {
  AdvancedPanel,
  AudioPanel,
  BatchPanel,
  ConvertPanel,
  FilterPanel,
  MergePanel,
  MetadataPanel,
  SubtitlePanel,
  TasksPanel,
  TrimPanel,
} from "./features/panels";
import { pickFiles } from "./features/common";
import { listJobs, runtimeInfo } from "./lib/tauri";
import { useAppStore } from "./store/useAppStore";
import type { JobSnapshot } from "./types";
import { cn } from "./lib/utils";

type PanelKey =
  | "convert"
  | "trim"
  | "merge"
  | "filter"
  | "audio"
  | "subtitle"
  | "metadata"
  | "batch"
  | "advanced"
  | "tasks";

const NAV_ITEMS: {
  key: PanelKey;
  label: string;
  icon: typeof Film;
}[] = [
  { key: "convert", label: "转换", icon: Film },
  { key: "trim", label: "剪辑", icon: Scissors },
  { key: "merge", label: "合并", icon: GitMerge },
  { key: "filter", label: "滤镜", icon: Wand2 },
  { key: "audio", label: "音频", icon: AudioLines },
  { key: "subtitle", label: "字幕", icon: Captions },
  { key: "metadata", label: "元数据", icon: Settings2 },
  { key: "batch", label: "批量", icon: FolderGit2 },
  { key: "advanced", label: "高级", icon: Sparkles },
  { key: "tasks", label: "任务", icon: ListChecks },
];

const PANELS: Record<PanelKey, ReactNode> = {
  convert: <ConvertPanel />,
  trim: <TrimPanel />,
  merge: <MergePanel />,
  filter: <FilterPanel />,
  audio: <AudioPanel />,
  subtitle: <SubtitlePanel />,
  metadata: <MetadataPanel />,
  batch: <BatchPanel />,
  advanced: <AdvancedPanel />,
  tasks: <TasksPanel />,
};

export default function App() {
  const [active, setActive] = useState<PanelKey>("convert");
  const [dragging, setDragging] = useState(false);
  const files = useAppStore((state) => state.files);
  const addFiles = useAppStore((state) => state.addFiles);
  const removeFile = useAppStore((state) => state.removeFile);
  const clearFiles = useAppStore((state) => state.clearFiles);
  const setJobs = useAppStore((state) => state.setJobs);
  const upsertJob = useAppStore((state) => state.upsertJob);
  const setRuntime = useAppStore((state) => state.setRuntime);
  const dark = useAppStore((state) => state.dark);
  const toggleTheme = useAppStore((state) => state.toggleTheme);
  const runtime = useAppStore((state) => state.runtime);

  useEffect(() => {
    document.documentElement.classList.toggle("dark", dark);
  }, [dark]);

  useEffect(() => {
    let disposed = false;
    const setup = async () => {
      const unlistenTask = await listen<JobSnapshot>("task-update", (event) => {
        upsertJob(event.payload);
      });
      const unlistenDrag = await getCurrentWebview().onDragDropEvent((event) => {
        if (event.payload.type === "drop") {
          addFiles(event.payload.paths);
          setDragging(false);
        } else if (event.payload.type === "over") {
          setDragging(true);
        } else if (event.payload.type === "leave") {
          setDragging(false);
        }
      });
      const snapshots = await listJobs();
      if (!disposed) setJobs(snapshots);
      const runtime = await runtimeInfo();
      if (!disposed) setRuntime(runtime);
      return () => {
        unlistenTask();
        unlistenDrag();
      };
    };
    void setup();
    return () => {
      disposed = true;
    };
  }, [addFiles, setJobs, setRuntime, upsertJob]);

  const openFiles = async () => {
    const selected = await pickFiles(true);
    if (selected.length) addFiles(selected);
  };

  return (
    <TooltipProvider>
      <div className="flex h-full overflow-hidden bg-background text-foreground">
        <aside className="flex w-52 shrink-0 flex-col border-r border-border bg-sidebar text-sidebar-foreground">
          <div className="flex h-14 items-center gap-2 px-4">
            <MonitorPlay className="h-5 w-5 text-primary" />
            <div className="min-w-0">
              <p className="truncate text-sm font-semibold">FFmpeg Studio</p>
              <p className="truncate text-[11px] text-sidebar-muted">本地媒体工具</p>
            </div>
          </div>
          <Separator className="bg-white/10" />
          <nav className="flex-1 space-y-1 overflow-y-auto p-2">
            {NAV_ITEMS.map((item) => {
              const Icon = item.icon;
              return (
                <button
                  key={item.key}
                  onClick={() => setActive(item.key)}
                  className={cn(
                    "flex w-full items-center gap-3 rounded-md px-3 py-2 text-left text-sm transition-colors",
                    active === item.key
                      ? "bg-white/10 text-white"
                      : "text-sidebar-foreground/70 hover:bg-white/5 hover:text-sidebar-foreground",
                  )}
                >
                  <Icon className="h-4 w-4 shrink-0" />
                  <span>{item.label}</span>
                </button>
              );
            })}
          </nav>
          <div className="p-3">
            <Button
              variant="outline"
              size="sm"
              className="w-full border-white/15 bg-transparent text-sidebar-foreground hover:bg-white/10"
              onClick={toggleTheme}
            >
              {dark ? <Sun className="h-4 w-4" /> : <Moon className="h-4 w-4" />}
              {dark ? "亮色" : "暗色"}
            </Button>
          </div>
        </aside>

        <main className="flex min-w-0 flex-1 flex-col">
          <header className="flex h-14 shrink-0 items-center justify-between border-b border-border bg-card/70 px-4 backdrop-blur">
            <div className="min-w-0">
              <h1 className="truncate text-sm font-semibold">
                {NAV_ITEMS.find((item) => item.key === active)?.label}
              </h1>
              <p className="truncate text-[11px] text-muted-foreground">
                {runtime
                  ? `${runtime.source} · ${runtime.version.split(" ").slice(0, 2).join(" ")}`
                  : "正在检测 FFmpeg 运行时"}
              </p>
            </div>
            <Button size="sm" onClick={openFiles}>
              <FilePlus2 className="h-4 w-4" />
              打开文件
            </Button>
          </header>

          <div className="flex min-h-0 flex-1">
            <section className="min-w-0 flex-1 overflow-y-auto p-5">{PANELS[active]}</section>
            <aside className="flex w-80 shrink-0 flex-col border-l border-border bg-card/45">
              <div className="flex h-11 items-center justify-between px-4">
                <span className="text-sm font-medium">文件列表</span>
                {files.length ? (
                  <Button variant="ghost" size="sm" onClick={clearFiles}>
                    清空
                  </Button>
                ) : null}
              </div>
              <Separator />
              <div className="min-h-0 flex-1 overflow-y-auto p-3">
                <div
                  className={cn(
                    "mb-3 rounded-lg border-2 border-dashed p-4 text-center transition-colors",
                    dragging ? "border-primary bg-primary/10" : "border-border bg-card",
                  )}
                >
                  <MonitorPlay className="mx-auto mb-2 h-6 w-6 text-muted-foreground" />
                  <p className="text-xs text-muted-foreground">拖拽文件到窗口，或点击添加</p>
                  <Button variant="outline" size="sm" className="mt-2" onClick={openFiles}>
                    添加文件
                  </Button>
                </div>
                <div className="space-y-2">
                  {files.map((file) => (
                    <div
                      key={file}
                      className="group flex items-center gap-2 rounded-md border bg-card p-2"
                    >
                      <span className="min-w-0 flex-1 truncate text-xs">
                        {file.split(/[\\/]/).pop()}
                      </span>
                      <button
                        className="text-muted-foreground hover:text-destructive"
                        onClick={() => removeFile(file)}
                        aria-label="移除文件"
                      >
                        <X className="h-4 w-4" />
                      </button>
                    </div>
                  ))}
                  {files.length === 0 ? (
                    <p className="px-2 py-6 text-center text-xs text-muted-foreground">
                      尚未添加文件
                    </p>
                  ) : null}
                </div>
              </div>
            </aside>
          </div>
        </main>
      </div>
    </TooltipProvider>
  );
}
