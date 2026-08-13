import * as React from "react";
import { open, save } from "@tauri-apps/plugin-dialog";
import { FilePlus2, FolderOpen, Info, Play, Save, Trash2 } from "lucide-react";

import { Button } from "../components/ui/button";
import { Input } from "../components/ui/input";
import { Label } from "../components/ui/label";
import { Select, type SelectOption } from "../components/ui/select";
import { Slider } from "../components/ui/slider";
import { Switch } from "../components/ui/switch";
import { Tooltip, TooltipContent, TooltipProvider, TooltipTrigger } from "../components/ui/tooltip";
import { cn } from "../lib/utils";

export function PanelHeader({ title, description }: { title: string; description: string }) {
  return (
    <div className="flex items-start justify-between gap-4">
      <div>
        <h2 className="text-xl font-semibold text-foreground">{title}</h2>
        <p className="mt-1 text-sm text-muted-foreground">{description}</p>
      </div>
    </div>
  );
}

export function Field({
  label,
  hint,
  children,
  className,
}: {
  label: string;
  hint?: string;
  children: React.ReactNode;
  className?: string;
}) {
  return (
    <div className={cn("space-y-2", className)}>
      <div className="flex items-center gap-1.5">
        <Label>{label}</Label>
        {hint ? <Hint text={hint} /> : null}
      </div>
      {children}
    </div>
  );
}

export function Hint({ text }: { text: string }) {
  return (
    <TooltipProvider delayDuration={100}>
      <Tooltip>
        <TooltipTrigger asChild>
          <button
            type="button"
            className="inline-flex h-4 w-4 items-center justify-center rounded-full text-muted-foreground hover:bg-muted hover:text-foreground"
          >
            <Info className="h-3.5 w-3.5" />
          </button>
        </TooltipTrigger>
        <TooltipContent>{text}</TooltipContent>
      </Tooltip>
    </TooltipProvider>
  );
}

export function TextField({
  value,
  onChange,
  placeholder,
  type = "text",
}: {
  value: string;
  onChange: (value: string) => void;
  placeholder?: string;
  type?: string;
}) {
  return (
    <Input
      value={value}
      type={type}
      placeholder={placeholder}
      onChange={(event) => onChange(event.currentTarget.value)}
    />
  );
}

export function NumberField({
  value,
  onChange,
  min,
  max,
  step = 1,
}: {
  value: number;
  onChange: (value: number) => void;
  min?: number;
  max?: number;
  step?: number;
}) {
  return (
    <Input
      type="number"
      value={Number.isFinite(value) ? value : 0}
      min={min}
      max={max}
      step={step}
      onChange={(event) => {
        const next = Number(event.currentTarget.value);
        onChange(Number.isFinite(next) ? next : 0);
      }}
    />
  );
}

export function SelectField({
  value,
  onChange,
  options,
}: {
  value: string;
  onChange: (value: string) => void;
  options: SelectOption[];
}) {
  return (
    <Select
      value={value}
      options={options}
      onChange={(event) => onChange(event.currentTarget.value)}
    />
  );
}

export function SwitchField({
  checked,
  onChange,
  label,
}: {
  checked: boolean;
  onChange: (checked: boolean) => void;
  label?: string;
}) {
  return (
    <div className="flex items-center gap-2">
      <Switch checked={checked} onCheckedChange={onChange} />
      {label ? <span className="text-sm text-muted-foreground">{label}</span> : null}
    </div>
  );
}

export function SliderField({
  value,
  onChange,
  min,
  max,
  step,
  display,
}: {
  value: number;
  onChange: (value: number) => void;
  min: number;
  max: number;
  step: number;
  display?: string;
}) {
  return (
    <div className="flex items-center gap-3">
      <Slider
        className="flex-1"
        value={[value]}
        min={min}
        max={max}
        step={step}
        onValueChange={(values) => onChange(values[0])}
      />
      <span className="w-16 shrink-0 text-right text-xs tabular-nums text-muted-foreground">
        {display ?? value}
      </span>
    </div>
  );
}

export async function pickFiles(multiple = false, extensions: string[] = []): Promise<string[]> {
  const result = await open({
    multiple,
    directory: false,
    filters: extensions.length ? [{ name: "媒体文件", extensions }] : undefined,
  });
  if (Array.isArray(result)) {
    return result;
  }
  return result ? [result] : [];
}

export async function pickDirectory(): Promise<string | null> {
  const result = await open({ directory: true, multiple: false });
  return typeof result === "string" ? result : null;
}

export async function pickSavePath(
  defaultPath: string,
  extensions: string[],
): Promise<string | null> {
  const result = await save({
    defaultPath,
    filters: [{ name: "输出文件", extensions }],
  });
  return typeof result === "string" ? result : null;
}

export function FilePicker({
  value,
  onSelect,
  placeholder = "选择文件",
  extensions = [],
}: {
  value: string;
  onSelect: (value: string) => void;
  placeholder?: string;
  extensions?: string[];
}) {
  const handle = async () => {
    const files = await pickFiles(false, extensions);
    if (files[0]) onSelect(files[0]);
  };
  return (
    <div className="flex gap-2">
      <Input value={value} placeholder={placeholder} readOnly className="min-w-0 flex-1" />
      <Button variant="outline" size="icon" type="button" onClick={handle}>
        <FilePlus2 className="h-4 w-4" />
      </Button>
    </div>
  );
}

export function DirectoryPicker({
  value,
  onSelect,
}: {
  value: string;
  onSelect: (value: string) => void;
}) {
  const handle = async () => {
    const path = await pickDirectory();
    if (path) onSelect(path);
  };
  return (
    <div className="flex gap-2">
      <Input value={value} placeholder="选择输出目录" readOnly className="min-w-0 flex-1" />
      <Button variant="outline" size="icon" type="button" onClick={handle}>
        <FolderOpen className="h-4 w-4" />
      </Button>
    </div>
  );
}

export function SavePicker({
  value,
  onSelect,
  extensions,
}: {
  value: string;
  onSelect: (value: string) => void;
  extensions: string[];
}) {
  const handle = async () => {
    const path = await pickSavePath(value || `output.${extensions[0]}`, extensions);
    if (path) onSelect(path);
  };
  return (
    <div className="flex gap-2">
      <Input value={value} placeholder="选择输出文件" readOnly className="min-w-0 flex-1" />
      <Button variant="outline" size="icon" type="button" onClick={handle}>
        <Save className="h-4 w-4" />
      </Button>
    </div>
  );
}

export function RunButton({
  onClick,
  disabled,
  children = "开始处理",
}: {
  onClick: () => void;
  disabled?: boolean;
  children?: React.ReactNode;
}) {
  return (
    <Button
      variant="accent"
      size="lg"
      className="mt-2 w-full"
      onClick={onClick}
      disabled={disabled}
    >
      <Play className="h-4 w-4" />
      {children}
    </Button>
  );
}

export function RemoveButton({ onClick }: { onClick: () => void }) {
  return (
    <Button variant="ghost" size="icon" type="button" onClick={onClick}>
      <Trash2 className="h-4 w-4 text-destructive" />
    </Button>
  );
}
