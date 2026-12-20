// Sections that open and close (Your account, Settings). They start closed;
// the ones a person opens are remembered for their account in this browser.
// A link to the page with #id (for example /settings#updates) opens that
// section and brings it into view. Each heading is a button with
// aria-expanded, so it works with the keyboard and screen readers.
import { createContext, useCallback, useContext, useEffect, useId, useRef, useState, type ReactNode } from "react";
import { useLocation } from "react-router-dom";
import { ChevronDown } from "lucide-react";

interface Group {
  isOpen: (id: string) => boolean;
  toggle: (id: string, open: boolean) => void;
}

const FoldContext = createContext<Group | null>(null);

/** Opens the section a sub-section is in (and the one around it). */
const ParentContext = createContext<(() => void) | null>(null);

function storageKey(scope: string) {
  return `xbnc.folds.${scope}`;
}

function readOpen(scope: string): string[] {
  try {
    const v: unknown = JSON.parse(localStorage.getItem(storageKey(scope)) ?? "[]");
    return Array.isArray(v) ? v.filter((x): x is string => typeof x === "string").slice(0, 100) : [];
  } catch {
    return [];
  }
}

function writeOpen(scope: string, ids: string[]) {
  try {
    localStorage.setItem(storageKey(scope), JSON.stringify(ids));
  } catch {
    // Private mode or storage full: the sections just start closed next time.
  }
}

/** The sections of one page; `scope` names the page and the account
 * ("7.profile"), so each person keeps their own. */
export function FoldGroup({ scope, children }: { scope: string; children: ReactNode }) {
  // Read once: the page is drawn again (and this read again) for another account.
  const [open, setOpen] = useState<string[]>(() => readOpen(scope));
  const isOpen = useCallback((id: string) => open.includes(id), [open]);
  const toggle = useCallback(
    (id: string, on: boolean) => {
      setOpen((cur) => {
        const next = on ? (cur.includes(id) ? cur : [...cur, id]) : cur.filter((x) => x !== id);
        writeOpen(scope, next);
        return next;
      });
    },
    [scope],
  );
  return <FoldContext.Provider value={{ isOpen, toggle }}>{children}</FoldContext.Provider>;
}

function reducedMotion() {
  return typeof window.matchMedia === "function" && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

/** A section that opens and closes. `id` is also its address (#id). Inside
 * another Fold use `sub` (a lighter row with an h3). */
export function Fold({
  id,
  title,
  icon,
  summary,
  sub,
  className,
  children,
}: {
  id: string;
  title: ReactNode;
  icon?: ReactNode;
  /** A short state shown next to the title, also when closed ("On"). */
  summary?: ReactNode;
  sub?: boolean;
  className?: string;
  children: ReactNode;
}) {
  const group = useContext(FoldContext);
  const [own, setOwn] = useState(false);
  const open = group ? group.isOpen(id) : own;
  const set = (on: boolean) => (group ? group.toggle(id, on) : setOwn(on));
  const openParent = useContext(ParentContext);
  const openHere = () => {
    openParent?.();
    set(true);
  };
  const bodyId = useId();
  const ref = useRef<HTMLElement>(null);
  const location = useLocation();

  // A link to #id opens the section and shows it.
  useEffect(() => {
    if (location.hash !== `#${id}`) return;
    openHere();
    const el = ref.current;
    if (el) {
      requestAnimationFrame(() => el.scrollIntoView({ block: "start", behavior: reducedMotion() ? "auto" : "smooth" }));
    }
    // Only when the address changes, not every time the section opens or closes.
  }, [location.hash, location.key, id]);

  const H = sub ? "h3" : "h2";
  return (
    <section ref={ref} id={id} className={`fold${sub ? " fold-sub" : " panel"}${open ? " fold-open" : ""}`}>
      <H className="fold-title">
        <button type="button" className="fold-head" aria-expanded={open} aria-controls={bodyId} onClick={() => set(!open)}>
          {icon && <span className="fold-icon" aria-hidden>{icon}</span>}
          <span className="fold-name">{title}</span>
          {summary && <span className="fold-summary">{summary}</span>}
          <ChevronDown className="fold-chevron" size={sub ? 18 : 20} aria-hidden />
        </button>
      </H>
      <div id={bodyId} className={`fold-body${className ? ` ${className}` : ""}`} hidden={!open}>
        <ParentContext.Provider value={openHere}>{children}</ParentContext.Provider>
      </div>
    </section>
  );
}
