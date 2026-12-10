<script lang="ts">
  import { goto } from "$app/navigation";
  import { page } from "$app/state";
  import { invoke } from "@tauri-apps/api/core";
  import { errorMessage } from "$lib/errors";
  import { locale, t } from "$lib/i18n/locale.svelte";
  import CourseTag from "$lib/components/course/CourseTag.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import EmptyState from "$lib/components/ui/EmptyState.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import { isTyping } from "$lib/workspace/keys";
  import {
    changedLabel,
    materialRows,
    sampleMaterials,
    type CourseMaterials,
    type Material,
    type MaterialSection,
  } from "$lib/workspace/materials/materials";
  import { getWorkspace } from "$lib/workspace/workspace.svelte";

  type TextRun = {
    text: string;
    href?: string;
    strong?: boolean;
    italic?: boolean;
    code?: boolean;
    br?: boolean;
  };

  type PageBlock =
    | { type: "heading"; level: number; text: string }
    | { type: "paragraph"; runs: TextRun[] }
    | { type: "list"; ordered: boolean; items: TextRun[][] }
    | { type: "table"; headers: string[]; rows: string[][] }
    | { type: "code"; text: string }
    | { type: "quote"; text: string };

  type MaterialPageContent = {
    title: string;
    modified: string | null;
    blocks: PageBlock[];
    url: string;
  };

  /** In-memory page cache for instant switching between variants and revisited pages. */
  const pageCache = new Map<string, MaterialPageContent>();

  const ws = getWorkspace();
  $effect(() => ws.ensureMaterials());

  const courseId = $derived(Number(page.url.searchParams.get("course") ?? NaN));
  const materialId = $derived(Number(page.url.searchParams.get("id") ?? NaN));

  const data = $derived(ws.demo ? sampleMaterials() : ws.materials.data);
  const course = $derived<CourseMaterials | undefined>(
    (data?.courses ?? []).find((c) => c.id === courseId) ??
      (data?.courses ?? []).find((c) =>
        c.sections.some((s) => s.materials.some((m) => m.id === materialId)),
      ),
  );
  const located = $derived.by(
    (): {
      section: MaterialSection;
      material: Material;
    } | null => {
      if (!course) return null;
      for (const section of course.sections) {
        const found = section.materials.find((m) => m.id === materialId);
        if (found) return { section, material: found };
      }
      return null;
    },
  );

  const material = $derived(located?.material ?? null);
  const section = $derived(located?.section ?? null);
  const courseLabel = $derived(course ? ws.classroomName(course.name) : null);

  /** If this page is part of a folded variant set (e.g. Groups 1-3, 4-6...), allow switching inline. */
  const variantSet = $derived.by(() => {
    if (!section || !material) return null;
    for (const row of materialRows(section.materials)) {
      if (
        row.kind === "set" &&
        row.variants.some((v) => v.material.id === material.id)
      ) {
        return row;
      }
    }
    return null;
  });

  /** Flat list of readable `page` materials in this course for Prev / Next links. */
  const coursePages = $derived.by(() => {
    if (!course) return [];
    const seen = new Set<number>();
    const list: Material[] = [];
    for (const sec of course.sections) {
      for (const row of materialRows(sec.materials)) {
        if (row.kind === "single") {
          if (row.material.kind === "page" && !seen.has(row.material.id)) {
            seen.add(row.material.id);
            list.push(row.material);
          }
        } else {
          // Treat a folded variant group as one logical stop unless user picks a chip.
          const currentVariant = row.variants.find(
            (v) => v.material.id === materialId,
          )?.material;
          const pick = currentVariant ?? row.variants[0]?.material;
          if (pick && pick.kind === "page" && !seen.has(pick.id)) {
            seen.add(pick.id);
            list.push(pick);
          }
        }
      }
    }
    return list;
  });

  const currentIndex = $derived(
    coursePages.findIndex((m) => m.id === material?.id),
  );
  const prevPage = $derived(
    currentIndex > 0 ? coursePages[currentIndex - 1] : null,
  );
  const nextPage = $derived(
    currentIndex >= 0 && currentIndex + 1 < coursePages.length
      ? coursePages[currentIndex + 1]
      : null,
  );

  let loading = $state(false);
  let error = $state("");
  let content = $state<MaterialPageContent | null>(null);
  let requestId = 0;
  let scrollProgress = $state(0);

  function updateScroll() {
    const scrollable =
      document.documentElement.scrollHeight - window.innerHeight;
    scrollProgress =
      scrollable > 120
        ? Math.min(1, Math.max(0, window.scrollY / scrollable))
        : 0;
  }

  function samplePageContent(target: Material): MaterialPageContent {
    return {
      title: target.name,
      modified: "Last modified: Monday, 9 December 2026, 08:15",
      url: target.url,
      blocks: [
        {
          type: "paragraph",
          runs: [
            {
              text: "Inline page reading loads the full Classroom page from your signed-in session in the desktop app. This browser preview shows how multi-section instructions, inline formatting, lists and tables are laid out.",
            },
          ],
        },
        { type: "heading", level: 2, text: "Deliverables" },
        {
          type: "list",
          ordered: true,
          items: [
            [
              { text: "Capture the topology in " },
              { text: "Packet Tracer", strong: true },
              { text: " and export the configuration table." },
            ],
            [
              { text: "Verify gateway reachability using " },
              { text: "ping -c 4", code: true },
              { text: " between every VLAN." },
            ],
            [
              {
                text: "Upload your lab report before the deadline listed on Classroom.",
              },
            ],
          ],
        },
        { type: "heading", level: 2, text: "Subnet allocation" },
        {
          type: "table",
          headers: ["Segment", "Prefix", "Usable hosts"],
          rows: [
            ["Lab A", "192.168.10.0/26", "62"],
            ["Lab B", "192.168.10.64/26", "62"],
            ["Management", "192.168.10.128/28", "14"],
          ],
        },
      ],
    };
  }

  async function loadPage(target: Material, force = false) {
    const id = ++requestId;
    if (!force && target.url) {
      const cached = pageCache.get(target.url);
      if (cached) {
        content = cached;
        error = "";
        loading = false;
        return;
      }
    }
    loading = true;
    error = "";
    content = null;
    if (ws.demo || !ws.auth.native) {
      content = samplePageContent(target);
      loading = false;
      return;
    }
    try {
      const fetched = await invoke<MaterialPageContent>(
        "classroom_get_material_page",
        { url: target.url },
      );
      if (id !== requestId) return;
      pageCache.set(target.url, fetched);
      content = fetched;
    } catch (err) {
      if (id !== requestId) return;
      error = errorMessage(
        err,
        "Classroom could not open this page. Please try again.",
      );
    } finally {
      if (id === requestId) loading = false;
    }
  }

  $effect(() => {
    if (material && (material.url || ws.demo)) {
      void loadPage(material);
    }
  });

  function backToMaterials() {
    const dest = course ? `/materials?course=${course.id}` : "/materials";
    void goto(dest);
  }

  function openSibling(target: Material) {
    const cid = course?.id ?? courseId;
    void goto(`/materials/read?course=${cid}&id=${target.id}`, {
      replaceState: true,
    });
  }

  function onkeydown(event: KeyboardEvent) {
    if (
      event.key === "Escape" &&
      !isTyping(event) &&
      !ws.commandOpen &&
      !ws.sheetOpen &&
      !ws.shortcutsOpen &&
      !ws.logoutOpen &&
      !ws.checkInOpen
    ) {
      event.preventDefault();
      backToMaterials();
    }
  }

  const showSection = $derived(
    !!section?.title.trim() &&
      section.title.trim().toLowerCase() !==
        (material?.name ?? "").trim().toLowerCase(),
  );
</script>

<svelte:head>
  <title>{content?.title || material?.name || t("Materials")} · MIA++</title>
</svelte:head>

<svelte:window {onkeydown} onscroll={updateScroll} onresize={updateScroll} />

{#snippet runsView(runs: TextRun[])}
  {#each runs as run, index (index)}
    {#if run.br}
      <br />
    {:else if run.href}
      <a
        class="inline-link"
        href={run.href}
        target="_blank"
        rel="noopener noreferrer"
        onclick={(event) => ws.openExternal(event, run.href!)}
      >
        {#if run.code}<code>{run.text}</code
          >{:else if run.strong && run.italic}<strong
            ><em>{run.text}</em></strong
          >{:else if run.strong}<strong>{run.text}</strong
          >{:else if run.italic}<em>{run.text}</em>{:else}{run.text}{/if}
      </a>
    {:else if run.code}
      <code>{run.text}</code>
    {:else if run.strong && run.italic}
      <strong><em>{run.text}</em></strong>
    {:else if run.strong}
      <strong>{run.text}</strong>
    {:else if run.italic}
      <em>{run.text}</em>
    {:else}
      {run.text}
    {/if}
  {/each}
{/snippet}

<div class="reader-shell">
  <header class="topbar">
    <button type="button" class="back" onclick={backToMaterials}>
      <Icon name="arrow-left" size={16} class="nudge-back" />
      <span>{t("Materials")}</span>
    </button>
    <div class="top-actions">
      {#if material?.url}
        <Button
          size="sm"
          variant="secondary"
          iconRight="arrow-square-out"
          onclick={() => ws.openExternal(null, material!.url)}
        >
          {t("Open in Classroom")}
        </Button>
      {/if}
    </div>
    {#if scrollProgress > 0}
      <span
        class="progress"
        style:transform={`scaleX(${scrollProgress})`}
        aria-hidden="true"
      ></span>
    {/if}
  </header>

  <div class="measure">
    {#if !material && !ws.demo && !data}
      <div class="reader-skeleton" aria-busy="true">
        <span class="skeleton" style="height: 2rem; width: 65%"></span>
        <span class="skeleton" style="height: 1rem; width: 92%"></span>
        <span class="skeleton" style="height: 1rem; width: 84%"></span>
      </div>
    {:else if !material}
      <EmptyState icon="books" title={t("Page not found")}>
        {t("This material is not in your current Classroom list.")}
        {#snippet action()}
          <Button size="sm" variant="secondary" onclick={backToMaterials}>
            {t("Back to Materials")}
          </Button>
        {/snippet}
      </EmptyState>
    {:else}
      <header class="doc-head">
        {#if course}
          <!-- A run of facts: a line that wraps never starts or ends on a dot. -->
          <div class="meta-line facts">
            <span class="fact-course"
              ><CourseTag name={course.name} size="sm" />{courseLabel}</span
            >
            {#if showSection && section}
              <span>{section.title}</span>
            {/if}
            {#if material.updatedAt != null}
              <span class="num"
                >{changedLabel(
                  material.updatedAt,
                  ws.today,
                  locale.language,
                )}</span
              >
            {/if}
          </div>
        {/if}
        <h1 class="doc-title">{content?.title || material.name}</h1>

        {#if variantSet}
          <div
            class="variant-bar"
            role="navigation"
            aria-label={variantSet.name}
          >
            {#if variantSet.label}
              <span class="variant-label">{variantSet.label}</span>
            {/if}
            {#each variantSet.variants as v (v.material.id)}
              <button
                type="button"
                class="variant-chip num"
                class:active={v.material.id === material.id}
                aria-current={v.material.id === material.id
                  ? "page"
                  : undefined}
                onclick={() => openSibling(v.material)}
              >
                {v.text}
              </button>
            {/each}
          </div>
        {/if}
      </header>

      {#if loading}
        <div class="reader-skeleton" aria-busy="true">
          <span class="skeleton" style="height: 1rem; width: 78%"></span>
          <span class="skeleton" style="height: 1rem; width: 96%"></span>
          <span class="skeleton" style="height: 1rem; width: 88%"></span>
          <span class="skeleton" style="height: 5rem; width: 100%"></span>
          <span class="skeleton" style="height: 1rem; width: 72%"></span>
          <span class="skeleton" style="height: 1rem; width: 90%"></span>
        </div>
      {:else if error}
        <EmptyState icon="warning-circle" title={t("Could not read page")}>
          {error}
          {#snippet action()}
            <Button
              size="sm"
              variant="secondary"
              onclick={() => loadPage(material!, true)}
            >
              {t("Try again")}
            </Button>
          {/snippet}
        </EmptyState>
      {:else if content}
        <article class="doc-body">
          {#if !content.blocks.length}
            <p class="empty">
              {t(
                "This page has no readable text. Open it in Classroom to view it.",
              )}
            </p>
          {:else}
            {#each content.blocks as block, index (index)}
              {#if block.type === "heading"}
                <h2 class="h" data-level={block.level}>{block.text}</h2>
              {:else if block.type === "paragraph"}
                <p class="p">{@render runsView(block.runs)}</p>
              {:else if block.type === "list"}
                {#if block.ordered}
                  <ol class="list">
                    {#each block.items as item, i (i)}
                      <li>{@render runsView(item)}</li>
                    {/each}
                  </ol>
                {:else}
                  <ul class="list">
                    {#each block.items as item, i (i)}
                      <li>{@render runsView(item)}</li>
                    {/each}
                  </ul>
                {/if}
              {:else if block.type === "table"}
                <div class="table-wrap">
                  <table>
                    {#if block.headers.length}
                      <thead>
                        <tr>
                          {#each block.headers as cell, i (i)}
                            <th>{cell}</th>
                          {/each}
                        </tr>
                      </thead>
                    {/if}
                    <tbody>
                      {#each block.rows as row, r (r)}
                        <tr>
                          {#each row as cell, c (c)}
                            <td>{cell}</td>
                          {/each}
                        </tr>
                      {/each}
                    </tbody>
                  </table>
                </div>
              {:else if block.type === "code"}
                <pre class="code"><code>{block.text}</code></pre>
              {:else if block.type === "quote"}
                <blockquote class="quote">{block.text}</blockquote>
              {/if}
            {/each}
          {/if}

          {#if content.modified}
            <p class="modified">{content.modified}</p>
          {/if}
        </article>
      {/if}

      {#if prevPage || nextPage}
        <nav class="pager" aria-label={t("Other pages in this course")}>
          {#if prevPage}
            <button
              type="button"
              class="pager-btn prev"
              onclick={() => openSibling(prevPage!)}
            >
              <span class="pager-dir"
                ><Icon name="arrow-left" size={13} class="nudge-back" />
                {t("Previous")}</span
              >
              <span class="pager-name">{prevPage.name}</span>
            </button>
          {:else}
            <span></span>
          {/if}
          {#if nextPage}
            <button
              type="button"
              class="pager-btn next"
              onclick={() => openSibling(nextPage!)}
            >
              <span class="pager-dir"
                >{t("Next")}
                <Icon name="arrow-right" size={13} class="nudge" /></span
              >
              <span class="pager-name">{nextPage.name}</span>
            </button>
          {/if}
        </nav>
      {/if}
    {/if}
  </div>
</div>

<style>
  .reader-shell {
    min-height: 100%;
    display: flex;
    flex-direction: column;
  }
  .topbar {
    position: sticky;
    top: 0;
    z-index: 20;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    min-height: var(--header-height);
    padding: 0 var(--page-gutter);
    background: color-mix(
      in oklch,
      var(--bg) var(--bar-fill, 92%),
      transparent
    );
    -webkit-backdrop-filter: var(--bar-blur);
    backdrop-filter: var(--bar-blur);
    border-bottom: 1px solid var(--line);
  }
  .progress {
    position: absolute;
    left: 0;
    right: 0;
    bottom: -1px;
    height: 2px;
    background: var(--accent);
    transform-origin: left;
    pointer-events: none;
  }
  .back {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1-5);
    height: 2rem;
    padding: 0 var(--space-2);
    margin-inline-start: calc(var(--space-2) * -1);
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--fg-muted);
    font: inherit;
    font-size: var(--text-sm);
    font-weight: 500;
    cursor: pointer;
    transition:
      color var(--dur-1) var(--ease-out),
      background-color var(--dur-1) var(--ease-out);
  }
  .back:hover {
    color: var(--fg);
    background: var(--hover);
  }
  @media (pointer: coarse) {
    .back {
      min-height: var(--target-touch);
    }
  }
  .measure {
    width: 100%;
    max-width: 48rem;
    margin: 0 auto;
    padding: var(--space-6) var(--page-gutter) var(--space-12);
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
  }
  .doc-head {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding-bottom: var(--space-5);
    border-bottom: 1px solid var(--line);
  }
  .meta-line {
    row-gap: var(--space-1);
    font-size: var(--text-xs);
    color: var(--fg-muted);
  }
  .doc-title {
    margin: 0;
    font-family: var(--font-display);
    font-size: var(--text-2xl);
    font-weight: 400;
    line-height: 1.15;
    letter-spacing: -0.02em;
    color: var(--fg);
    overflow-wrap: anywhere;
  }
  .variant-bar {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-1-5);
    margin-top: var(--space-1);
  }
  .variant-label {
    font-size: var(--text-xs);
    color: var(--fg-muted);
    margin-inline-end: var(--space-1);
  }
  .variant-chip {
    min-height: 1.75rem;
    padding: 0 var(--space-2-5, 0.625rem);
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    background: var(--surface);
    color: var(--fg-muted);
    font: inherit;
    font-size: var(--text-xs);
    font-weight: 500;
    cursor: pointer;
    transition:
      background-color var(--dur-1) var(--ease-out),
      border-color var(--dur-1) var(--ease-out),
      color var(--dur-1) var(--ease-out);
  }
  .variant-chip:hover {
    color: var(--fg);
    border-color: var(--line-strong);
    background: var(--hover);
  }
  .variant-chip.active {
    background: var(--primary);
    border-color: var(--primary);
    color: var(--primary-on);
  }
  .reader-skeleton {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .doc-body {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    font-size: var(--text-md);
    line-height: 1.7;
    color: var(--fg);
    overflow-wrap: anywhere;
  }
  .h {
    margin: var(--space-3) 0 0;
    font-family: var(--font-sans);
    font-size: var(--text-lg);
    font-weight: 600;
    line-height: 1.3;
    letter-spacing: -0.01em;
    color: var(--fg);
  }
  .p {
    margin: 0;
    max-width: 56ch;
  }
  .list {
    margin: 0;
    max-width: 56ch;
    padding-left: 1.5rem;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  ol.list {
    list-style: decimal;
  }
  ul.list {
    list-style: disc;
  }
  .list li::marker {
    color: var(--fg-muted);
  }
  .table-wrap {
    overflow-x: auto;
    border: 1px solid var(--line);
    border-radius: var(--radius-md);
    background: var(--surface);
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: var(--text-sm);
    line-height: 1.5;
  }
  /* A cell keeps its words whole, such as an address or a prefix: the
     table scrolls sideways rather than breaking one mid-way. */
  th,
  td {
    overflow-wrap: normal;
    padding: var(--space-2-5, 0.625rem) var(--space-3);
    text-align: left;
    border-bottom: 1px solid var(--line);
    vertical-align: top;
  }
  th {
    background: var(--surface-2);
    font-weight: 600;
    color: var(--fg);
  }
  tbody tr:last-child td {
    border-bottom: 0;
  }
  .code {
    margin: 0;
    padding: var(--space-4);
    border-radius: var(--radius-md);
    background: var(--surface-2);
    border: 1px solid var(--line);
    font-family: var(--font-mono);
    font-size: var(--text-xs);
    line-height: 1.55;
    overflow-x: auto;
    white-space: pre-wrap;
  }
  .doc-body code {
    font-family: var(--font-mono);
    font-size: var(--text-sm);
    background: var(--surface-2);
    border: 1px solid var(--line);
    padding: 0.0625rem var(--space-1);
    border-radius: var(--radius-xs);
  }
  .code code {
    background: transparent;
    border: 0;
    padding: 0;
    font-size: inherit;
  }
  .quote {
    margin: 0;
    max-width: 56ch;
    padding: var(--space-2) var(--space-4);
    border-left: 2px solid var(--line-strong);
    color: var(--fg-muted);
  }
  .inline-link {
    color: var(--accent-ink);
    text-decoration: underline;
    text-decoration-color: color-mix(
      in oklch,
      var(--accent-ink) 45%,
      transparent
    );
    text-underline-offset: 0.2em;
    transition: text-decoration-color var(--dur-1) var(--ease-out);
  }
  .inline-link:hover {
    text-decoration-color: currentColor;
  }
  .empty,
  .modified {
    margin: 0;
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .modified {
    margin-top: var(--space-4);
    padding-top: var(--space-4);
    border-top: 1px solid var(--line);
  }
  .pager {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-3);
    padding-top: var(--space-5);
    border-top: 1px solid var(--line);
  }
  .pager-btn {
    display: flex;
    flex-direction: column;
    gap: var(--space-0-5);
    padding: var(--space-3) var(--space-4);
    border: 1px solid var(--line);
    border-radius: var(--radius-md);
    background: var(--surface);
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
    min-width: 0;
    transition:
      background-color var(--dur-1) var(--ease-out),
      border-color var(--dur-1) var(--ease-out);
  }
  .pager-btn.next {
    text-align: right;
    align-items: flex-end;
  }
  .pager-btn:hover {
    background: var(--hover);
    border-color: var(--line-strong);
  }
  .pager-dir {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    font-size: var(--text-xs);
    color: var(--fg-muted);
  }
  .pager-name {
    font-size: var(--text-sm);
    font-weight: 500;
    color: var(--fg);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    max-width: 100%;
  }
  @media (max-width: 47.99rem) {
    .topbar {
      top: calc(3rem + env(safe-area-inset-top));
      min-height: 2.75rem;
    }
    .measure {
      padding: var(--space-5) var(--page-gutter) var(--space-10);
      gap: var(--space-5);
    }
    .doc-title {
      font-size: var(--text-xl);
    }
    .doc-body {
      font-size: var(--text-base);
      line-height: 1.65;
    }
    .h {
      font-size: var(--text-md);
    }
  }
  @media (max-width: 36rem) {
    .pager {
      grid-template-columns: 1fr;
    }
  }
</style>
