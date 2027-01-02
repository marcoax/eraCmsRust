# Available skills

A skill is a set of instructions that a coding agent follows for one kind of task. The repository includes them, so there is nothing to install. In Claude Code, type the command, or describe the task and let the agent choose the skill. Other agents find the same files in `.agents/skills/`.

The agent works in your checkout. Review its changes before you commit them.

## eraCmsRust skills

| Task | Command | Read more |
| --- | --- | --- |
| Add an Admin Section, for a new entity or an existing model | `/eracms-rust-admin-module` | [Add an Admin Section](walkthroughs/add-an-admin-section.md), a real run |
| Add a language, or complete one that is partly translated | `/eracms-rust-adding-a-language` | [Adding a language](#adding-a-language) |
| Start the app locally and log in to its admin | `/running-the-app` | [Local development](installation.md#local-development) |

### Adding a language

```text
/eracms-rust-adding-a-language <code or name> <admin|frontend|both> [--update]
```

| Example | Result |
| --- | --- |
| `/eracms-rust-adding-a-language fr both` | The admin and the website in French |
| `/eracms-rust-adding-a-language French admin` | The admin only |
| `/eracms-rust-adding-a-language fr frontend` | The website only |
| `/eracms-rust-adding-a-language it both --update` | The missing Italian texts are added; the existing ones stay as they are |

- The language must be in `resources/languages.json`. The admin takes two-letter codes only.
- For the website, the agent proposes the translated addresses and waits for your confirmation. The addresses of a language that is already online change only if you say yes.
- In the admin, give the contact and news pages the same slug in that language as their new address, or the menu opens a plain page instead.
- The agent translates the interface, not the content you wrote in the admin.
- The layout is not adapted to right-to-left languages.
- At the end the agent runs the tests and lists the terms a speaker of the language should review.

To see what a language lacks without changing your catalogs, run the following command. It needs Cargo to build the app and runs `lang:publish` in a temporary directory that it removes afterwards.

```shell
node .agents/skills/eracms-rust-adding-a-language/scripts/missing-translations.mjs fr both
```

To translate by hand, see [Translating the website](installation.md#translating-the-website) and the section after it.

## Laravel for Rust skills

The other skills in `.agents/skills/` teach the agent the framework: models, authentication, validation, queues, Inertia pages, tests and upgrades. The agent loads them on its own when the task needs them.
