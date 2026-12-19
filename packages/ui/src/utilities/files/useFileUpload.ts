"use client";

import Uppy from "@uppy/core";
import { useEffect, useRef, useState } from "react";

type UploadSession = {
  uppy: Uppy;
  process: FileProcessor | null;
  controller: AbortController | null;
};

type FileProcessor = (file: File, signal?: AbortSignal) => void | Promise<void>;

export function useFileUpload({
  accept,
  disabled = false,
  maxFileSize,
  onFile,
}: {
  accept?: string;
  disabled?: boolean;
  maxFileSize?: number;
  onFile?: FileProcessor;
}) {
  const instance = useRef<UploadSession | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    const uppy = new Uppy({
      autoProceed: true,
      restrictions: {
        maxNumberOfFiles: 1,
        maxFileSize: maxFileSize ?? null,
        allowedFileTypes:
          accept
            ?.split(",")
            .map((type) => type.trim())
            .filter(Boolean) ?? null,
      },
    });
    const session: UploadSession = { uppy, process: null, controller: null };
    instance.current = session;
    let active = true;
    setBusy(false);
    uppy.on("restriction-failed", (_file, failure) => {
      if (active) setError(failure.message);
    });
    uppy.addUploader(async (ids) => {
      const process = session.process;
      const controller = session.controller;
      if (!process || !controller || !active) return;
      const files = ids.map((id) => uppy.getFile(id));
      uppy.emit("upload-start", files);
      await Promise.all(
        files.map(async (file) => {
          try {
            if (!(file.data instanceof File)) throw new Error("Choose a local file.");
            await process(file.data, controller.signal);
            if (active && !controller.signal.aborted)
              uppy.emit("upload-success", file, { status: 200, body: {} });
          } catch (failure) {
            if (!active || controller.signal.aborted) return;
            const cause =
              failure instanceof Error ? failure : new Error("The file could not be processed.");
            setError(cause.message);
            uppy.emit("upload-error", file, cause);
          }
        }),
      );
      session.process = null;
      session.controller = null;
      if (active) setBusy(false);
    });
    uppy.on("complete", () => uppy.cancelAll());
    return () => {
      active = false;
      session.controller?.abort();
      if (instance.current === session) instance.current = null;
      uppy.destroy();
    };
  }, [accept, maxFileSize]);

  function select(file: File | undefined) {
    const session = instance.current;
    if (!file || disabled || !onFile || !session || session.process) return;
    setError(null);
    session.process = onFile;
    session.controller = new AbortController();
    try {
      session.uppy.addFile(file);
      setBusy(true);
    } catch (failure) {
      session.controller.abort();
      session.controller = null;
      session.process = null;
      setError(failure instanceof Error ? failure.message : "The file could not be added.");
    }
  }
  return { select, error, busy };
}
