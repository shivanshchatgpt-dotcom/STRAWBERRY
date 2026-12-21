import { useEffect, useState } from "react";
import type { ReactNode } from "react";
import { useAppStore } from "../../store/appStore";
import { SearchBox } from "../Search/SearchBox";
import { DashboardView } from "../Dashboard/DashboardView";
import { ScreensView } from "../Screens/ScreensView";
import { InboxView } from "../Inbox/InboxView";
import { PlannerView } from "../Planner/PlannerView";
import { AmbientMemoryView } from "../AmbientMemory/AmbientMemoryView";
import { GhostPanel } from "../Ghost/GhostPanel";
import { AutonomyPanel } from "../Autonomy/AutonomyPanel";
import { HealthLensView } from "../Health/HealthLensView";
import { StoryExportView } from "../Story/StoryExportView";
import { DatabaseView } from "../Database/DatabaseView";
import { DocxView } from "../Docx/DocxView";
import { ProjectsView } from "../Projects/ProjectsView";
import { MemoryPanel } from "../Memory/MemoryPanel";
import { LeftSidebar } from "./LeftSidebar";
import { RightSidebar } from "./RightSidebar";
import { DialogsHost } from "../Dialogs/DialogsHost";
import { ToastHost } from "../Toast/ToastHost";
import { WellnessOverlayHost } from "../Wellness/WellnessOverlayHost";
import strawberryIcon from "../../assets/strawberry-icon.png";
import type { View } from "./viewTypes";

/** Application shell with grouped navigation and shared dialogs. */
export function AppLayout({ children }: { children: ReactNode }) {
  const openDialog = useAppStore((s) => s.openDialog);
  const currentRootId = useAppStore((s) => s.currentRootId);
  const currentChatId = useAppStore((s) => s.currentChatId);
  const searchResults = useAppStore((s) => s.searchResults);
  const goHome = useAppStore((s) => s.goHome);
  const clearSearch = useAppStore((s) => s.clearSearch);

  const [view, setView] = useState<View>("dashboard");
  const [memoryRequest, setMemoryRequest] = useState<{ id: string } | null>(null);
  const inDetailView = Boolean(currentRootId) || Boolean(currentChatId) || searchResults !== null;

  // Store the requested memory before routing so newly mounted panels receive it.
  useEffect(() => {
    const w = window as Window & { __strawberry_open_memory?: (id: string) => void };
    w.__strawberry_open_memory = (id) => {
      goHome();
      setMemoryRequest({ id });
      setView("memory");
    };
    return () => { delete w.__strawberry_open_memory; };
  }, [goHome]);

  const navigate = (v: View) => {
    if (v !== "settings") setMemoryRequest(null);
    if (v === "dashboard") {
      clearSearch();
      goHome();
      setView("dashboard");
      return;
    }
    if (v === "settings") {
      openDialog({ kind: "settings" });
      return;
    }
    // Leave the knowledge browser when switching to another main section.
    clearSearch();
    if (v !== "progress") goHome();
    setView(v === "calendar" ? "planner" : v);
  };

  // Keyboard: Ctrl/Cmd+1..5 for the first five views.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (!(e.ctrlKey || e.metaKey)) return;
      const map: Record<string, View> = {
        "1": "dashboard",
        "2": "progress",
        "3": "system_scan",
        "4": "outbox",
        "5": "planner",
      };
      const v = map[e.key];
      if (v) {
        e.preventDefault();
        navigate(v);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  const [theme, setTheme] = useState(
    () => document.documentElement.dataset.theme || "light",
  );

  const toggleTheme = () => {
    const next = theme === "dark" ? "light" : "dark";
    document.documentElement.dataset.theme = next;
    localStorage.setItem("strawberry-theme-v3", next);
    setTheme(next);
  };

  const centerView = (() => {
    // Knowledge view always shows the real tree browser (HomeView with the
    // saved roots, or BrowserView once a root is open). This is where all
    // saved content lives — it must never be shadowed by the dashboard.
    if (view === "progress") return children;
    if (inDetailView) return children;
    switch (view) {
      case "system_scan": return <ScreensView />;
      case "calendar":    return <PlannerView />;
      case "outbox":      return <InboxView />;
      case "planner":     return <PlannerView />;
      case "ambient":     return <AmbientMemoryView />;
      case "ghost":       return <GhostPanel />;
      case "autonomy":    return <AutonomyPanel />;
      case "health":      return <HealthLensView />;
      case "story":       return <StoryExportView />;
      case "database":    return <DatabaseView />;
      case "docx":        return <DocxView />;
      case "projects":    return <ProjectsView />;
      case "memory":      return <MemoryPanel openRequest={memoryRequest} />;
      case "memory_search":      return <MemoryPanel />;
      case "memory_detail":      return <MemoryPanel />;
      case "memory_create":      return <MemoryPanel />;
      case "memory_images":      return <MemoryPanel />;
      case "memory_credentials": return <MemoryPanel />;
      case "memory_watchers":    return <MemoryPanel />;
      case "memory_activity":    return <MemoryPanel />;
      default:            return <DashboardView />;
    }
  })();

  return (
    <div className="app-shell">
      <div className="bg-image" aria-hidden />
      <div className="bg-veil" aria-hidden />

      {/* In-app wellness reminder popup — always visible even if the
          OS-level popup window fails (e.g. some Wayland compositors). */}
      <WellnessOverlayHost />

      <header className="topbar">
        <button
          className="brand"
          onClick={() => navigate("dashboard")}
          title="Strawberry — Dashboard (Ctrl+1)"
          aria-label="Strawberry dashboard"
        >
          <span className="logo">
            <img src={strawberryIcon} alt="" className="brand-img" />
          </span>
        </button>

        <SearchBox />
        <div className="topbar-spacer" />

        {!currentRootId && (
          <button
            className="btn"
            onClick={() => openDialog({ kind: "create-root" })}
            title="Ctrl/Cmd+Shift+N"
          >
            + New Index
          </button>
        )}
        <button
          className="theme-toggle"
          title="Toggle theme (dark / light)"
          aria-label="Toggle theme"
          onClick={toggleTheme}
        >
          {theme === "dark" ? "☀️" : "🌙"}
        </button>
        <span className="offline-chip" title="All data stays on this machine">
          Offline · Local
        </span>
      </header>

      <div className="main-area">
        <LeftSidebar active={inDetailView ? "progress" : view} onNavigate={navigate} />
        <main className="center-pane">{centerView}</main>
        <RightSidebar />
      </div>
      <DialogsHost />
      <ToastHost />
    </div>
  );
}
