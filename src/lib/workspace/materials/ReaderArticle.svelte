<script lang="ts" module>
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

  /** A Classroom page as the backend reads it: text in blocks and the links
   *  it has checked, never HTML. */
  export type MaterialPageContent = {
    title: string;
    /** Classroom's own line about the last change. */
    modified: string | null;
    blocks: PageBlock[];
    url: string;
  };
</script>

<script lang="ts">
  import type { Attachment } from "svelte/attachments";
  import { getWorkspace } from "../workspace.svelte";

  /** A Classroom page set for reading. Its links open in the browser. */
  let { content }: { content: MaterialPageContent } = $props();
  const ws = getWorkspace();

  /** Lecturers start at any heading size, so the sizes a page uses count
   *  from its largest one: h2, h3, and h4 for whatever is smaller. */
  const levels = $derived(
    [
      ...new Set(
        content.blocks.flatMap((block) =>
          block.type === "heading" ? block.level : [],
        ),
      ),
    ].sort((a, b) => a - b),
  );
  const headingTag = (level: number) =>
    `h${Math.min(levels.indexOf(level), 2) + 2}`;

  /** A table wider than its box can be scrolled from the keyboard too. */
  const keyboardScroll: Attachment<HTMLElement> = (box) => {
    const observer = new ResizeObserver(() => {
      if (box.scrollWidth > box.clientWidth) box.tabIndex = 0;
      else box.removeAttribute("tabindex");
    });
    observer.observe(box);
    return () => observer.disconnect();
  };
</script>

{#snippet words(run: TextRun)}
  {#if run.code}
    <code class:whole={run.text.length <= 24}>{run.text}</code>
  {:else if run.strong && run.italic}
    <strong><em>{run.text}</em></strong>
  {:else if run.strong}
    <strong>{run.text}</strong>
  {:else if run.italic}
    <em>{run.text}</em>
  {:else}
    {run.text}
  {/if}
{/snippet}

{#snippet runsView(runs: TextRun[])}
  {#each runs as run, index (index)}
    {#if run.br}
      <br />
    {:else if run.href}
      <a
        href={run.href}
        target="_blank"
        rel="noopener noreferrer"
        onclick={(event) => ws.openExternal(event, run.href!)}
      >
        {@render words(run)}
      </a>
    {:else}
      {@render words(run)}
    {/if}
  {/each}
{/snippet}

<article aria-labelledby="page-title">
  {#each content.blocks as block, index (index)}
    {#if block.type === "heading"}
      <svelte:element this={headingTag(block.level)} class="heading"
        >{block.text}</svelte:element
      >
    {:else if block.type === "paragraph"}
      <p>{@render runsView(block.runs)}</p>
    {:else if block.type === "list"}
      <svelte:element this={block.ordered ? "ol" : "ul"} class="list">
        {#each block.items as item, i (i)}
          <li>{@render runsView(item)}</li>
        {/each}
      </svelte:element>
    {:else if block.type === "table"}
      <div class="rows table-scroll" {@attach keyboardScroll}>
        <table>
          {#if block.headers.length}
            <thead>
              <tr>
                {#each block.headers as cell, i (i)}
                  <th scope="col">{cell}</th>
                {/each}
              </tr>
            </thead>
          {/if}
          <tbody>
            {#each block.rows as row, r (r)}
              <tr>
                {#each row as cell, c (c)}
                  <td
                    class={{
                      whole: cell.length <= 12,
                      sentence: cell.length > 20,
                    }}>{cell}</td
                  >
                {/each}
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {:else if block.type === "code"}
      <pre class="panel"><code>{block.text}</code></pre>
    {:else if block.type === "quote"}
      <blockquote>{block.text}</blockquote>
    {/if}
  {/each}
  {#if content.modified}<p class="modified">{content.modified}</p>{/if}
</article>

<style>
  article {
    font-size: var(--text-md);
    line-height: 1.65;
    overflow-wrap: anywhere;
  }
  /* Lines stop where they are still easy to follow; tables and code take the
     whole column. */
  article > :not(.rows, .panel) {
    max-width: 42rem;
  }
  article > * + * {
    margin-top: var(--space-5);
  }
  article > * + .heading {
    margin-top: var(--space-10);
  }
  article > .heading + * {
    margin-top: var(--space-3);
  }
  .heading {
    line-height: 1.3;
  }
  h2 {
    font-size: var(--text-lg);
  }
  h3 {
    font-size: var(--text-md);
  }
  h4 {
    color: var(--fg-muted);
    font-size: var(--text-base);
  }
  a {
    text-decoration: underline;
    text-decoration-color: var(--fg-muted);
    text-underline-offset: 0.2em;
    transition: text-decoration-color var(--dur-1) var(--ease-out);
  }
  a:hover {
    text-decoration-color: currentColor;
  }
  /* List items and quotes start on the line that tables and code start on. */
  .list,
  blockquote {
    padding-inline-start: var(--space-6);
  }
  ul {
    list-style: disc;
  }
  ol {
    list-style: decimal;
  }
  li + li {
    margin-top: var(--space-2);
  }
  li::marker {
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  blockquote {
    color: var(--fg-muted);
  }
  /* What a student types has to show every character: "--" is two hyphens,
     not one long dash. */
  code {
    font-variant-ligatures: none;
  }
  :not(pre) > code {
    padding-inline: var(--space-1);
    border: 1px solid var(--line);
    border-radius: var(--radius-xs);
    background: var(--surface-2);
    font-size: var(--text-base);
    -webkit-box-decoration-break: clone;
    box-decoration-break: clone;
  }
  /* A short command, a date or a room code is never split over two lines. */
  .whole {
    white-space: nowrap;
  }
  pre {
    background: var(--surface-2);
    font-size: var(--text-sm);
    line-height: 1.6;
    white-space: pre-wrap;
  }
  .table-scroll {
    overflow-x: auto;
    scrollbar-width: thin;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: var(--text-base);
    font-variant-numeric: tabular-nums;
    line-height: 1.5;
  }
  /* A cell keeps its words whole, such as an address or a prefix: the
     table scrolls sideways rather than breaking one mid-way. */
  th,
  td {
    padding: var(--space-3);
    overflow-wrap: normal;
    text-align: start;
    vertical-align: top;
  }
  :is(th, td):first-child {
    padding-inline-start: var(--inset);
  }
  :is(th, td):last-child {
    padding-inline-end: var(--inset);
  }
  thead {
    background: var(--surface-2);
  }
  th {
    font-weight: 600;
  }
  tr + tr,
  thead + tbody > tr:first-child {
    border-top: 1px solid var(--line);
  }
  /* Room for a sentence, so it is not stacked a word a line. */
  .sentence {
    min-width: 10rem;
  }
  /* Columns stand closer together on a phone, so more tables fit. */
  @media (max-width: 47.99rem) {
    th,
    td {
      padding-inline: var(--space-2);
    }
  }
  .modified {
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
</style>
