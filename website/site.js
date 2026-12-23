// The copy button and the WebMCP tools. Answers are read from the page when asked,
// so the English and Persian pages share this file.
const PAGES = { en: "/", fa: "/fa/" };
const REPOSITORY = "https://github.com/cocodedk/wifi-keep";
const STATUS_RESET_MS = 2500;
const NO_INPUT = { type: "object", properties: {}, additionalProperties: false };

const text = (selector) => document.querySelector(selector).textContent.replace(/\s+/g, " ").trim();
const language = () => document.documentElement.lang;
const installCommands = () => document.querySelector("#install-commands").textContent.trim();

async function copyInstallCommands() {
  const commands = installCommands();
  try {
    await navigator.clipboard.writeText(commands);
    return { copied: true, commands };
  } catch {
    return { copied: false, commands };
  }
}

const tools = [
  {
    name: "describe",
    description: "Say what is on this page: a summary, its language, sections, install commands, tools and links.",
    inputSchema: NO_INPUT,
    annotations: { readOnlyHint: true },
    execute: async () => ({
      site: "wifi-keep",
      summary: text(".lede"),
      language: language(),
      sections: [...document.querySelectorAll("main section[id]")].map(({ id }) => ({ id, heading: text(`#${id} h2`) })),
      install_commands: installCommands(),
      tools: tools.map(({ name }) => name),
      links: { repository: REPOSITORY, languages: PAGES },
    }),
  },
  {
    name: "copy_install_commands",
    description: "Copy the install commands to the visitor's clipboard and return them; nothing is run.",
    inputSchema: NO_INPUT,
    execute: copyInstallCommands,
  },
  {
    name: "switch_language",
    description: "Open this page in English (en) or Persian (fa) and return the language it will be in.",
    inputSchema: {
      type: "object",
      properties: { language: { type: "string", enum: Object.keys(PAGES) } },
      required: ["language"],
      additionalProperties: false,
    },
    execute: async (input) => {
      const wanted = input?.language;
      if (typeof wanted !== "string" || !Object.hasOwn(PAGES, wanted)) {
        return { ok: false, error: "language must be one of the allowed values", allowed: Object.keys(PAGES) };
      }
      const changed = wanted !== language();
      // Leave after the answer is delivered.
      if (changed) setTimeout(() => location.assign(PAGES[wanted]), 0);
      return { ok: true, language: wanted, changed };
    },
  },
];

const button = document.querySelector("#copy-install");
const status = document.querySelector("#copy-status");
button.addEventListener("click", async () => {
  const { copied } = await copyInstallCommands();
  status.textContent = copied ? button.dataset.done : button.dataset.failed;
  setTimeout(() => { status.textContent = ""; }, STATUS_RESET_MS);
});

if (document.modelContext) {
  for (const tool of tools) {
    // One refused tool must not stop the rest.
    Promise.resolve(document.modelContext.registerTool(tool)).catch(() => {});
  }
}
