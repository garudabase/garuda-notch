<script lang="ts">
  const MONTHS = [
    "January", "February", "March", "April", "May", "June",
    "July", "August", "September", "October", "November", "December",
  ];
  const WEEKDAYS = ["M", "T", "W", "T", "F", "S", "S"];
  const AGENDA_MOCK = [
    { time: "09:30", title: "Daily Standup", tag: "Work", color: "#89b4fa" },
    { time: "13:00", title: "UI/UX Polish", tag: "Design", color: "#cba6f7" },
    { time: "16:00", title: "Rust IPC Review", tag: "Code", color: "#94e2d5" },
    { time: "19:30", title: "Evening Break", tag: "Personal", color: "#fab387" },
  ];

  let viewYear = $state(new Date().getFullYear());
  let viewMonth = $state(new Date().getMonth());
  let page = $state<0 | 1>(0);
  let slideDir = $state<"next" | "prev">("next");
  let lastSwipe = 0;

  interface DayCell {
    day: number;
    inMonth: boolean;
    isToday: boolean;
  }

  const cells = $derived.by((): DayCell[] => {
    const firstDay = new Date(viewYear, viewMonth, 1).getDay();
    const startOffset = (firstDay + 6) % 7;
    const daysInMonth = new Date(viewYear, viewMonth + 1, 0).getDate();
    const daysInPrev = new Date(viewYear, viewMonth, 0).getDate();
    const now = new Date();
    const out: DayCell[] = [];

    for (let i = startOffset - 1; i >= 0; i--) {
      out.push({ day: daysInPrev - i, inMonth: false, isToday: false });
    }
    for (let d = 1; d <= daysInMonth; d++) {
      const isToday = viewYear === now.getFullYear() && viewMonth === now.getMonth() && d === now.getDate();
      out.push({ day: d, inMonth: true, isToday });
    }
    const rem = 42 - out.length;
    for (let n = 1; n <= rem; n++) {
      out.push({ day: n, inMonth: false, isToday: false });
    }
    return out;
  });

  function prevMonth() {
    slideDir = "prev";
    if (viewMonth === 0) {
      viewMonth = 11;
      viewYear--;
    } else {
      viewMonth--;
    }
  }

  function nextMonth() {
    slideDir = "next";
    if (viewMonth === 11) {
      viewMonth = 0;
      viewYear++;
    } else {
      viewMonth++;
    }
  }

  function handleWheel(e: WheelEvent) {
    const isHoriz = Math.abs(e.deltaX) > Math.abs(e.deltaY) || e.shiftKey;
    e.preventDefault();
    const now = Date.now();
    if (now - lastSwipe < 220) return;

    if (isHoriz && page === 0) {
      const dx = e.shiftKey ? e.deltaY : e.deltaX;
      if (dx === 0) return;
      lastSwipe = now;
      if (dx > 0) nextMonth();
      else prevMonth();
      return;
    }

    if (!isHoriz) {
      if (e.deltaY > 15 && page === 0) {
        lastSwipe = now;
        page = 1;
      } else if (e.deltaY < -15 && page === 1) {
        lastSwipe = now;
        page = 0;
      }
    }
  }
</script>

<section class="cal" onwheel={handleWheel} aria-label={page === 0 ? "Calendar" : "Agenda"}>
  <div class="cal-head">
    <span class="cal-title">{page === 0 ? "Calendar" : "Agenda"}</span>
    <div class="cal-dots">
      <button class:active={page === 0} onclick={() => (page = 0)} aria-label="Calendar view"></button>
      <button class:active={page === 1} onclick={() => (page = 1)} aria-label="Agenda view"></button>
    </div>
  </div>

  {#if page === 0}
    <div class="cal-body">
      <div class="cal-nav">
        <button onclick={prevMonth} aria-label="Previous month">‹</button>
        <span>{MONTHS[viewMonth]} {viewYear}</span>
        <button onclick={nextMonth} aria-label="Next month">›</button>
      </div>

      <div class="cal-viewport">
        {#key `${viewYear}-${viewMonth}`}
          <div class="cal-grid" class:from-right={slideDir === "next"} class:from-left={slideDir === "prev"}>
            {#each WEEKDAYS as wd}
              <div class="wd">{wd}</div>
            {/each}
            {#each cells as cell}
              <div class="day" class:muted={!cell.inMonth} class:today={cell.isToday}>
                {cell.day}
              </div>
            {/each}
          </div>
        {/key}
      </div>
    </div>
  {:else}
    <div class="agenda-list">
      {#each AGENDA_MOCK as item}
        <div class="agenda-item">
          <span class="agenda-bar" style:background={item.color}></span>
          <div class="agenda-meta">
            <div class="agenda-title">{item.title}</div>
            <div class="agenda-sub">{item.time} • {item.tag}</div>
          </div>
        </div>
      {/each}
    </div>
  {/if}
</section>

<style>
  .cal {
    width: 208px;
    flex-shrink: 0;
    background: rgba(255, 255, 255, 0.08);
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: 12px;
    padding: 10px 12px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .cal-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .cal-title {
    font-size: 11px;
    font-weight: 700;
    color: #f2ede4;
  }

  .cal-dots {
    display: flex;
    gap: 4px;
  }

  .cal-dots button {
    width: 5px;
    height: 5px;
    padding: 0;
    border: none;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.25);
    cursor: pointer;
    transition: width 160ms, background 140ms;
  }

  .cal-dots button.active {
    width: 12px;
    background: #89b4fa;
  }

  .cal-body, .agenda-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
    animation: slideUp 180ms cubic-bezier(0.22, 1, 0.36, 1);
  }

  .agenda-item {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 7px 8px;
    border-radius: 8px;
    background: rgba(255, 255, 255, 0.06);
    border: 1px solid rgba(255, 255, 255, 0.08);
  }

  .agenda-bar {
    width: 3px;
    height: 22px;
    border-radius: 999px;
    flex-shrink: 0;
  }

  .agenda-meta { min-width: 0; }
  .agenda-title { font-size: 11px; font-weight: 700; color: #eae2d4; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .agenda-sub { font-size: 9px; color: #9e9689; margin-top: 1px; }

  @keyframes slideUp {
    from { opacity: 0; transform: translateY(8px); }
    to { opacity: 1; transform: translateY(0); }
  }

  .cal-nav {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 11px;
    font-weight: 700;
  }

  .cal-nav button {
    background: transparent;
    border: none;
    color: #d0c8ba;
    width: 22px;
    height: 22px;
    border-radius: 6px;
    cursor: pointer;
    font-size: 14px;
    line-height: 1;
  }

  .cal-nav button:hover {
    background: rgba(255, 255, 255, 0.14);
  }

  .cal-viewport {
    overflow: hidden;
  }

  .cal-grid {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    gap: 3px;
    text-align: center;
    font-size: 10px;
  }

  .cal-grid.from-right {
    animation: slideFromRight 170ms cubic-bezier(0.22, 1, 0.36, 1);
  }

  .cal-grid.from-left {
    animation: slideFromLeft 170ms cubic-bezier(0.22, 1, 0.36, 1);
  }

  @keyframes slideFromRight {
    from { opacity: 0; transform: translateX(18px); }
    to { opacity: 1; transform: translateX(0); }
  }

  @keyframes slideFromLeft {
    from { opacity: 0; transform: translateX(-18px); }
    to { opacity: 1; transform: translateX(0); }
  }

  .wd {
    color: #9e9689;
    font-weight: 700;
    padding-bottom: 2px;
  }

  .day {
    height: 24px;
    display: flex;
    align-items: center;
    justify-content: center;
    border-radius: 6px;
    color: #eae2d4;
  }

  .day.muted {
    color: rgba(234, 226, 212, 0.35);
  }

  .day.today {
    background: linear-gradient(135deg, #89b4fa, #cba6f7);
    color: #11111b;
    font-weight: 700;
  }
</style>
