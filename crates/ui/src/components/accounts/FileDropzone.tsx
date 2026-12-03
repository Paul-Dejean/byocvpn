import { DragEvent, useRef, useState } from "react";
import { FileText, Upload, X } from "lucide-react";
import { toAppError } from "../../lib/appError";
import { readTextFile } from "../../lib/readTextFile";
import { IconButton } from "../primitives/IconButton";
import { Link } from "../primitives/Link";
import { TextArea } from "../primitives/TextArea";

interface FileDropzoneProps {
  label: string;
  accept: string;
  value: string;
  onChange: (content: string) => void;
  onFileLoaded?: (content: string) => void;
  pastePlaceholder?: string | undefined;
  errorMessage?: string | undefined;
  alreadyConfigured?: boolean;
}

interface LoadedFile {
  name: string;
  size: number;
}

export function FileDropzone({
  label,
  accept,
  value,
  onChange,
  onFileLoaded,
  pastePlaceholder,
  errorMessage = "This file could not be read.",
  alreadyConfigured = false,
}: FileDropzoneProps) {
  const fileInputRef = useRef<HTMLInputElement>(null);
  const [loadedFile, setLoadedFile] = useState<LoadedFile | null>(null);
  const [isDragging, setIsDragging] = useState(false);
  const [hasError, setHasError] = useState(false);
  const [isPasting, setIsPasting] = useState(false);

  async function loadFile(file: File) {
    if (!matchesAccept(file.name, accept)) {
      setHasError(true);
      setLoadedFile(null);
      return;
    }
    let content: string;
    try {
      content = await readTextFile(file);
    } catch (error) {
      setHasError(true);
      setLoadedFile(null);
      console.error(`Could not read ${file.name}:`, toAppError(error).message);
      return;
    }
    setHasError(false);
    setLoadedFile({ name: file.name, size: file.size });
    onChange(content);
    onFileLoaded?.(content);
  }

  function handleDrop(event: DragEvent<HTMLDivElement>) {
    event.preventDefault();
    setIsDragging(false);
    const file = event.dataTransfer.files[0];
    if (file) {
      void loadFile(file);
    }
  }

  function handleRemove() {
    setLoadedFile(null);
    setHasError(false);
    onChange("");
  }

  const hasPastedValue = loadedFile === null && value.length > 0;

  return (
    <div className="flex flex-col gap-1.5">
      <div className="flex items-center justify-between gap-3">
        <span className="text-body-sm text-fg-lighter">{label}</span>
        {!loadedFile && (
          <Link size="sm" onClick={() => setIsPasting((previous) => !previous)}>
            {isPasting ? "Upload a file instead" : "Paste instead"}
          </Link>
        )}
      </div>
      {loadedFile ? (
        <LoadedFileCard file={loadedFile} onRemove={handleRemove} />
      ) : isPasting || hasPastedValue ? (
        <TextArea value={value} onChange={onChange} placeholder={pastePlaceholder} mono rows={5} />
      ) : (
        <div
          onDragOver={(event) => {
            event.preventDefault();
            setIsDragging(true);
          }}
          onDragLeave={() => setIsDragging(false)}
          onDrop={handleDrop}
          className={`flex flex-col items-center gap-1.5 rounded-xl border border-dashed p-6 text-center transition-colors ${
            isDragging
              ? "border-bd-brand-strong bg-bg-brand-light"
              : hasError
                ? "border-bd-danger-strong"
                : "border-bd-moderate"
          }`}
        >
          <Upload
            size={20}
            className={isDragging ? "text-fg-brand-moderate" : "text-fg-moderate"}
          />
          {isDragging ? (
            <span className="text-body-sm text-fg-brand-moderate">Drop to add the file</span>
          ) : (
            <span className="text-body-sm text-fg-lighter">
              Drop your file here or{" "}
              <Link onClick={() => fileInputRef.current?.click()}>browse</Link>
            </span>
          )}
          <span className="text-caption text-fg-moderate">
            {alreadyConfigured
              ? "A key is already configured. Add a file to replace it."
              : "Stays on this device. Never uploaded."}
          </span>
          <input
            ref={fileInputRef}
            type="file"
            accept={accept}
            onChange={(event) => {
              const file = event.target.files?.[0];
              event.target.value = "";
              if (file) {
                void loadFile(file);
              }
            }}
            className="hidden"
          />
        </div>
      )}
      {hasError && <p className="text-caption text-fg-danger-medium">{errorMessage}</p>}
    </div>
  );
}

interface LoadedFileCardProps {
  file: LoadedFile;
  onRemove: () => void;
}

function LoadedFileCard({ file, onRemove }: LoadedFileCardProps) {
  return (
    <div className="flex items-center gap-3 rounded-lg bg-bg-light p-3">
      <FileText size={20} className="shrink-0 text-fg-moderate" />
      <div className="flex min-w-0 flex-1 flex-col">
        <span className="truncate text-body-sm font-medium text-fg-lighter">{file.name}</span>
        <span className="text-caption text-fg-moderate">
          {formatFileSize(file.size)} · Stays on this device
        </span>
      </div>
      <IconButton size="sm" onClick={onRemove} aria-label="Remove file">
        <X size={14} />
      </IconButton>
    </div>
  );
}

function matchesAccept(fileName: string, accept: string): boolean {
  const extensions = accept
    .split(",")
    .map((entry) => entry.trim().toLowerCase())
    .filter((entry) => entry.startsWith("."));
  if (extensions.length === 0) {
    return true;
  }
  const lowerName = fileName.toLowerCase();
  return extensions.some((extension) => lowerName.endsWith(extension));
}

function formatFileSize(bytes: number): string {
  if (bytes < 1024) {
    return `${bytes} B`;
  }
  return `${(bytes / 1024).toFixed(1)} KB`;
}
