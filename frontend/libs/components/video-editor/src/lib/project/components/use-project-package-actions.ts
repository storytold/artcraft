"use client";

import { useState } from "react";
import { useEditor } from "../../editor/use-editor";
import { useEditorAdapters } from "../../EditorProvider";
import {
  exportProjectPackage,
  importProjectPackage,
  ProjectPackageError,
  PROJECT_PACKAGE_EXTENSION,
  type ProjectPackageErrorCode,
} from "../package";

// One plain sentence per failure kind. The technical message stays in the
// console; people only need to know what happened and that nothing changed.
const PACKAGE_ERROR_TEXT: Record<ProjectPackageErrorCode, string> = {
  "no-project": "Open a project first.",
  "not-a-package": "This file isn't a project file.",
  "unsupported-version":
    "This file was made with a newer version of the editor.",
  invalid: "The file is damaged or incomplete.",
  "missing-media": "The file is damaged or incomplete.",
  "upload-failed": "Some media couldn't be added. Nothing was changed.",
  "open-failed": "The project couldn't be opened. Nothing was changed.",
};

function describePackageError(error: unknown): string | undefined {
  if (error instanceof ProjectPackageError)
    return PACKAGE_ERROR_TEXT[error.code];
  return error instanceof Error ? error.message : undefined;
}

// Menu actions for project packages: save the open project (timeline and
// media) as one file, or open such a file as a new project.
export function useProjectPackageActions() {
  const editor = useEditor();
  const { toast, exportSink } = useEditorAdapters();
  const [busy, setBusy] = useState<"export" | "import" | null>(null);

  const exportProject = async () => {
    if (busy) return;
    setBusy("export");
    try {
      const { blob, filename } = await exportProjectPackage({ editor });
      await exportSink.accept(
        { blob, filename, mime: "application/zip" },
        { saveToDisk: true, saveToLibrary: false },
      );
      toast.success("Project file saved", {
        description: "It holds the timeline and every media file.",
      });
    } catch (error) {
      console.error("Project file export failed:", error);
      toast.error("Couldn't save the project file", {
        description: describePackageError(error),
      });
    } finally {
      setBusy(null);
    }
  };

  const importFile = async (file: File) => {
    setBusy("import");
    toast.info("Opening project file", {
      description: "Adding its media. Large videos can take a while.",
    });
    try {
      // Persist the project that is open now before replacing it.
      await editor.project.prepareExit();
      const project = await importProjectPackage({ editor, file });
      toast.success("Project file opened", {
        description: project.metadata.name,
      });
    } catch (error) {
      console.error("Project file import failed:", error);
      toast.error("Couldn't open the project file", {
        description: describePackageError(error),
      });
    } finally {
      setBusy(null);
    }
  };

  // The picker input is created on demand rather than rendered, because
  // the menu that triggers it unmounts as soon as an item is chosen.
  const importProject = () => {
    if (busy) return;
    const input = document.createElement("input");
    input.type = "file";
    input.accept = `${PROJECT_PACKAGE_EXTENSION},application/zip`;
    input.addEventListener("change", () => {
      const file = input.files?.[0];
      if (file) void importFile(file);
    });
    input.click();
  };

  return { busy, exportProject, importProject, importFile };
}
