import { useEffect, useState } from "react";
import type { View } from "./viewTypes";

interface NavItem {
  id: View;
  icon: string;
  label: string;
  hint: string;
}

const DASHBOARD: NavItem = { id: "dashboard", icon: "▦", label: "Dashboard", hint: "Daily overview — Ctrl+1" };
const PLANNER: NavItem = { id: "planner", icon: "📅", label: "Planner", hint: "Calendar, habits, and focus — Ctrl+5" };

const GROUPS: { label: string; icon: string; items: NavItem[] }[] = [
  {
    label: "Knowledge",
    icon: "📚",
    items: [
      { id: "progress", icon: "🌳", label: "Saved Knowledge", hint: "Saved conversations and notes — Ctrl+2" },
      { id: "outbox", icon: "📥", label: "Capture Inbox", hint: "Captured items — Ctrl+4" },
      { id: "system_scan", icon: "📺", label: "Screen Memory", hint: "Screen captures — Ctrl+3" },
      { id: "memory", icon: "🧠", label: "Memory Library", hint: "Search, timeline, and relationships" },
      { id: "ambient", icon: "◉", label: "Ambient Memory", hint: "Background context collection" },
      { id: "ghost", icon: "◇", label: "Knowledge Graph", hint: "Explore relationships between saved items" },
    ],
  },
  {
    label: "Workspace",
    icon: "💼",
    items: [
      { id: "projects", icon: "🌿", label: "Projects & Sessions", hint: "Project context and workspace restoration" },
      { id: "docx", icon: "📄", label: "Documents", hint: "Local document workspace" },
      { id: "story", icon: "📖", label: "Story Export", hint: "Export an activity narrative" },
    ],
  },
  {
    label: "System",
    icon: "⚙",
    items: [
      { id: "autonomy", icon: "◈", label: "Autonomy", hint: "Automation and runtime control" },
      { id: "health", icon: "🩺", label: "System Health", hint: "Disk and cache inspection" },
      { id: "database", icon: "🗄️", label: "Local Database", hint: "Storage details and record counts" },
    ],
  },
];

export function LeftSidebar({
  active,
  onNavigate,
}: {
  active: View;
  onNavigate: (v: View) => void;
}) {
  const selected = active === "calendar" ? "planner" : active.startsWith("memory_") ? "memory" : active;
  const activeGroup = GROUPS.find((group) => group.items.some((item) => item.id === selected))?.label ?? null;
  const [expanded, setExpanded] = useState<string | null>(activeGroup);

  useEffect(() => {
    setExpanded(activeGroup);
  }, [activeGroup]);

  const renderItem = (item: NavItem) => (
    <button
      key={item.id}
      className={`rail-nav${selected === item.id ? " active" : ""}`}
      aria-current={selected === item.id ? "page" : undefined}
      onClick={() => onNavigate(item.id)}
      title={item.hint}
    >
      <span className="rail-nav-icon" aria-hidden>{item.icon}</span>
      <span className="rail-nav-label">{item.label}</span>
    </button>
  );

  const renderGroup = (group: typeof GROUPS[number]) => {
    const isOpen = expanded === group.label;
    const isActive = activeGroup === group.label;
    const id = `navigation-${group.label.toLowerCase()}`;
    return (
      <div className="rail-nav-group" key={group.label}>
        <button
          className={`rail-nav rail-group-toggle${isActive && !isOpen ? " active" : ""}`}
          aria-expanded={isOpen}
          aria-controls={id}
          onClick={() => setExpanded(isOpen ? null : group.label)}
        >
          <span className="rail-nav-icon" aria-hidden>{group.icon}</span>
          <span className="rail-nav-label">{group.label}</span>
          <span className="rail-group-chevron" aria-hidden>{isOpen ? "⌄" : "›"}</span>
        </button>
        <div className="rail-group-items" id={id} hidden={!isOpen}>
          {group.items.map(renderItem)}
        </div>
      </div>
    );
  };

  return (
    <aside className="left-rail" aria-label="Main navigation">
      <nav className="left-rail-inner" aria-label="Application sections">
        {renderItem(DASHBOARD)}
        {renderGroup(GROUPS[0])}
        {renderGroup(GROUPS[1])}
        {renderItem(PLANNER)}
        {renderGroup(GROUPS[2])}
      </nav>
      <div className="left-rail-bottom">
        <button className="rail-nav rail-nav-settings" onClick={() => onNavigate("settings")} title="Settings">
          <span className="rail-nav-icon" aria-hidden>⚙</span>
          <span className="rail-nav-label">Settings</span>
        </button>
      </div>
    </aside>
  );
}
