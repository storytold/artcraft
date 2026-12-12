"use client";

import { useRef, useState, type ReactNode } from "react";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "../ui/dropdown-menu";
import { useNavigate } from "react-router-dom";
import { ExportButton } from "./export-button";
import { useEditorAdapters } from "../../EditorProvider";
import { useEditor } from "../../editor/use-editor";
import {
  CommandIcon,
  FileExportIcon,
  FileImportIcon,
  Logout05Icon,
} from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";
import { ShortcutsDialog } from "../../actions/shortcuts-dialog";
import { RenameProjectDialog } from "../../project/components/rename-project-dialog";
import { DeleteProjectDialog } from "../../project/components/delete-project-dialog";
import { useProjectPackageActions } from "../../project/components/use-project-package-actions";
import { cn } from "../../utils/ui";
import { Button } from "../ui/button";

export interface EditorHeaderProps {
  // Optional host chrome rendered to the right of the export button (e.g.
  // the webapp's pricing/credits/task queue/profile cluster when the
  // global topbar is hidden).
  endSlot?: ReactNode;
  // Host route to navigate to when the user exits or deletes the open
  // project (the host owns routing; the editor shell has no routes).
  exitTo?: string;
}

export function EditorHeader({ endSlot, exitTo = "/projects" }: EditorHeaderProps) {
  return (
    <header className="bg-background flex h-[3.4rem] items-center justify-between px-3 pt-0.5">
      <div className="flex items-center gap-1">
        <ProjectDropdown exitTo={exitTo} />
        <EditableProjectName />
      </div>
      <nav className="flex items-center gap-2">
        <ExportButton />
        {endSlot}
      </nav>
    </header>
  );
}

function ProjectDropdown({ exitTo }: { exitTo: string }) {
  const [openDialog, setOpenDialog] = useState<
    "delete" | "rename" | "shortcuts" | null
  >(null);
  const [isExiting, setIsExiting] = useState(false);
  const navigate = useNavigate();
  const editor = useEditor();
  const activeProject = useEditor((e) => e.project.getActive());
  const { toast } = useEditorAdapters();
  const packageActions = useProjectPackageActions();

  const handleExit = async () => {
    if (isExiting) return;
    setIsExiting(true);

    try {
      await editor.project.prepareExit();
      editor.project.closeProject();
    } catch (error) {
      console.error("Failed to prepare project exit:", error);
    } finally {
      navigate(exitTo);
    }
  };

  const handleSaveProjectName = async (newName: string) => {
    if (
      activeProject &&
      newName.trim() &&
      newName !== activeProject.metadata.name
    ) {
      try {
        await editor.project.renameProject({
          id: activeProject.metadata.id,
          name: newName.trim(),
        });
      } catch (error) {
        toast.error("Failed to rename project", {
          description:
            error instanceof Error ? error.message : "Please try again",
        });
      } finally {
        setOpenDialog(null);
      }
    }
  };

  const handleDeleteProject = async () => {
    if (activeProject) {
      try {
        await editor.project.deleteProjects({
          ids: [activeProject.metadata.id],
        });
        navigate(exitTo);
      } catch (error) {
        toast.error("Failed to delete project", {
          description:
            error instanceof Error ? error.message : "Please try again",
        });
      } finally {
        setOpenDialog(null);
      }
    }
  };

  return (
    <>
      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <Button variant="ghost" size="icon" className="p-1 rounded-sm size-8">
            <div
              aria-label="Project menu"
              className="size-5 rounded-sm bg-foreground/80"
            />
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="start" className="z-100 w-44">
          <DropdownMenuItem
            onClick={handleExit}
            disabled={isExiting}
            icon={<HugeiconsIcon icon={Logout05Icon} />}
          >
            Exit project
          </DropdownMenuItem>

          <DropdownMenuItem
            onClick={() => setOpenDialog("shortcuts")}
            icon={<HugeiconsIcon icon={CommandIcon} />}
          >
            Shortcuts
          </DropdownMenuItem>

          <DropdownMenuSeparator />

          <DropdownMenuItem
            onClick={() => void packageActions.exportProject()}
            disabled={!activeProject || packageActions.busy !== null}
            icon={<HugeiconsIcon icon={FileExportIcon} />}
          >
            Export project file
          </DropdownMenuItem>

          <DropdownMenuItem
            onClick={packageActions.importProject}
            disabled={packageActions.busy !== null}
            icon={<HugeiconsIcon icon={FileImportIcon} />}
          >
            Import project file
          </DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>
      <RenameProjectDialog
        isOpen={openDialog === "rename"}
        onOpenChange={(isOpen) => setOpenDialog(isOpen ? "rename" : null)}
        onConfirm={(newName) => handleSaveProjectName(newName)}
        projectName={activeProject?.metadata.name || ""}
      />
      <DeleteProjectDialog
        isOpen={openDialog === "delete"}
        onOpenChange={(isOpen) => setOpenDialog(isOpen ? "delete" : null)}
        onConfirm={handleDeleteProject}
        projectNames={[activeProject?.metadata.name || ""]}
      />
      <ShortcutsDialog
        isOpen={openDialog === "shortcuts"}
        onOpenChange={(isOpen) => setOpenDialog(isOpen ? "shortcuts" : null)}
      />
    </>
  );
}

function EditableProjectName() {
  const editor = useEditor();
  const activeProject = useEditor((e) => e.project.getActive());
  const [isEditing, setIsEditing] = useState(false);
  const inputRef = useRef<HTMLInputElement>(null);
  const originalNameRef = useRef("");
  const { toast } = useEditorAdapters();

  const projectName = activeProject?.metadata.name || "";

  const startEditing = () => {
    if (isEditing) return;
    originalNameRef.current = projectName;
    setIsEditing(true);

    requestAnimationFrame(() => {
      inputRef.current?.select();
    });
  };

  const saveEdit = async () => {
    if (!inputRef.current || !activeProject) return;
    const newName = inputRef.current.value.trim();
    setIsEditing(false);

    if (!newName) {
      inputRef.current.value = originalNameRef.current;
      return;
    }

    if (newName !== originalNameRef.current) {
      try {
        await editor.project.renameProject({
          id: activeProject.metadata.id,
          name: newName,
        });
      } catch (error) {
        toast.error("Failed to rename project", {
          description:
            error instanceof Error ? error.message : "Please try again",
        });
      }
    }
  };

  const handleKeyDown = (event: React.KeyboardEvent) => {
    if (event.key === "Enter") {
      event.preventDefault();
      inputRef.current?.blur();
    } else if (event.key === "Escape") {
      event.preventDefault();
      if (inputRef.current) {
        inputRef.current.value = originalNameRef.current;
        inputRef.current.setSelectionRange(0, 0);
      }
      setIsEditing(false);
      inputRef.current?.blur();
    }
  };

  return (
    <input
      ref={inputRef}
      type="text"
      defaultValue={projectName}
      readOnly={!isEditing}
      onClick={startEditing}
      onBlur={saveEdit}
      onKeyDown={handleKeyDown}
      style={{ fieldSizing: "content" } as React.CSSProperties}
      className={cn(
        "text-[0.9rem] h-8 px-2 py-1 rounded-sm bg-transparent outline-none cursor-pointer hover:bg-accent hover:text-accent-foreground",
        isEditing && "ring-1 ring-ring cursor-text hover:bg-transparent",
      )}
    />
  );
}
