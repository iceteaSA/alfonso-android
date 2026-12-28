# Recorded requests and answers

Every folder here is an unchanged copy of the folder `test-vectors/` of its repository, with its own README and its own list of
checksums. The services have made them with their real handlers. All names, addresses and ids in them are invented there.

| Folder | Repository | Commit | What is in it |
|---|---|---|---|
| `agent-persona-v1` | `prefrontal` | `e4355ad1bd` (0.1.1, not under a tag yet) | the persona that works now beside the one that waits |
| `agent-configuration-v1` | `prefrontal` | after 0.1.2, before its tag: refusals say their `causes` | tools and flows of a Fonso, changing them, and every refusal |
| `agent-configuration-skills-v1` | `prefrontal` | the same | the list of the skills, choices, and a list that changes meanwhile |
| `worker-roles-v1` | `prefrontal` | `e4355ad1bd` (0.1.1, not under a tag yet) | whose roles the workers have |
| `plugin-access-v1` | `plexus`, there in `crates/plexus-module/tests/fixtures` | the tag `plugin-access-v1.13`, and four files from Service Connections 0.1.5 before its release, where refusals say why (`causes`) | which plugins a Fonso may use, and turning one on |
| `shared-permissions-writing-v1` | `plexus`, there in `crates/plexus-module/tests/fixtures` | the tag `shared-permissions-writing-v1.2` | a plugin that is turned on for all computers of a person |
| `ability-access-v1` | `cerebellum` | `d7868ecf52576040630a31986fdea19b7f50ea9f` | abilities, what each may reach, and every refusal |
| `ability-access-grant-items-v1` | `cerebellum` | the same | several abilities in one request |
| `causes-cerebellum-v1-pretag` | `cerebellum` | not under a tag yet | answers about abilities that also say their reasons as `causes`; the page stays the same with and without them |
| `project-pack-v1` | `entorhinal` | `7d7a41504c8e017d854b5210feebddafd9cfe09b` | the memory pack of a project |
| `memory-pack-v1` | `entorhinal` | the same | the same in an older form |

`SHA256SUMS` has the checksums of all files in the folders: `shasum -a 256 -c SHA256SUMS`. When a service records new answers, copy
its folder anew, make the sums anew and change the commit here. Don't edit a file to make a test pass.

`tests/behaviour/pages.txt` has what the page makes of each answer to a question. What a save makes of the answers to changes stands
in `tests/behaviour/answers.rs`.

No answer of `session_data.read` with the section `meta` is recorded. The one in the tests is made up and says so.
