# Words

Every sentence of the app, in `src/main/res/values/strings.xml` (those around a web page in `src/page`, see below), and a function for each kind of code of the core that says which one it is. `Ages` says how long ago something was and when that changes next, and `Sizes.kt` how large something is, in bytes, tokens, percent or money. A screen turns a `Sentence` into a text with `textsOf(resources).write(..)`.

| Object | What it has words for |
|---|---|
| `AppWords`, `JoinWords`, `BatchWords` | opening the app, signing in and out, pairing, and the offer to pair with several computers |
| `HomeWords`, `BoardWords`, `DetailsWords` | where a Fonso stands, its board, what it has done |
| `ArtifactWords`, `FilterWords` | what a Fonso has made and what has notes on it, the filter of the dock |
| `BellWords`, `QuestionWords` | what waits for the person, and a question |
| `NoticeWords` | the notices in the bell, and muting them |
| `HiringWords` | a proposal to hire or retire a Fonso, and hiring from this phone: the places, the form, and what became of a hire |
| `ApprovalWords`, `SignedWords`, `SettingsWords` | an approval; one whose yes is a signature; one that changes settings |
| `PromptWords` | Android's own page when it checks the person: before a yes, before a command, and when this phone signs something |
| `DeviceWords` | new devices of the account, removals, and a deletion of the account that somebody has asked for |
| `PermissionWords` | what is allowed without asking |
| `ChatWords`, `StepWords`, `PostWords` | a chat and the search in it, one step of the work, a message that is still on the phone |
| `DocumentWords`, `NoteWords` | a file, a page of the web, the notes on a document |
| `RoomWords`, `ShareWords`, `TapWords` | rooms, sharing from another app, what came of a command |
| `MemberWords`, `ThreadWords` | making a room, who is in it, leaving, ending and repairing it; the messages between two Fonsos |
| `MakeupWords`, `ContextWords`, `CommandWords` | what a Fonso is made of, what fills its context, the commands with "/" in its chat |
| `ShellsWords`, `RunWords` | the commands that a Fonso runs on its computer, the picture of how a consult or a campaign ran |
| `ProjectWords`, `FoldersWords`, `ReachWords`, `ProgramWords` | on a computer: a project, the folders for Fonsos, what this phone may use, installing a program |
| `PhoneWords` | the computers of this phone, its settings and asking for the deletion of the account |
| `ProfileWords` | what every Fonso knows about the person |
| `FlowWords` | flows, their templates and what became of a tap on one |
| `SignInWords`, `SecretWords` | sign-ins and keys for services and models, the secrets in the vault |
| `QuotaWords`, `BudgetWords` | how much of a subscription is left, what was spent and which limits there are |
| `VerifyWords`, `HistoryWords` | the sheet with which a computer asks whether it's you, the answers that a person has given |
| `SetupWords` | the Team and Setup tabs behind a Fonso's chat, a new plan, a move to another harness, and Do not disturb and Sleep (Context is in `ContextWords`) |
| `JourneyWords` | moving a Fonso to another computer: the sheet with the computers, how the start stands, and the card with the steps |
| `RecoveryWords` | the vault's recovery passkey file, opening one, and the page of the 24 words (the words themselves come from `RecoveryWords.list()` in the bridge) |
| `CatalogWords` | the catalog's list, its filter, the switch for automatic updates and the page of one package |
| `InstallWords` | the sheet that installs, updates or approves a package, and the review on it (the `sheet` and `text` of a catalog page) |
| `ConnectionWords` | the connections of plugins: the list, one connection and its settings, rules and tools, the sheet that adds a rule, and what was done in the person's name |
| `WritingWords` | the field for a message: its hint, the files beside the words and why one can't go |
| `PanelWords` | the panel of the creature: the model, the list of models, and why it wasn't changed |
| `VoiceWords` | a voice message in a field: its strip, why it couldn't be turned into text, what can be done next and why nothing was recorded |
| `ReadingWords` | what stands between and beside the words that a Fonso has written: "Show all", what isn't drawn, and what TalkBack says for a sign or a color |
| `LinkWords` | the sentence and the button of the question before a link opens whose words name another site |
| `CallWords` | a call with a Fonso: its page, the bar over other pages and the words of Android's own notification of a call (with the words of `call/`) |

Words that stand on a page whatever has happened, such as a heading or a button, have no function. A screen takes them from the resources of this module.

## For translators

A translator reads the sentences without the app and without its code. So `strings.xml` says it all, and its first lines say how a note is written:

- **Each place has a name and an example:** `<xliff:g id="computer" example="Studio">%1$s</xliff:g>`. The same thing has the same name everywhere. Names and examples are made up.
- **A label of one to three words has a note** that says what it is and where it stands. A longer sentence has one if somebody could read it in two ways. A note says what the translator can't see and never repeats the English.
- **A comment that begins with `[home]`** opens an area. Everything below it belongs there, up to the next one. A new sentence needs no more than to stand in the right group.
- **`translatable="false"`** is for names of products and for sentences of places and signs that are the same in every language. Quotation marks, brackets, and the space before a colon aren't.

**The sentences of `page/`** stand in a small file of their own, `src/page/res/values/strings.xml`. That module shows a web page in a process that loads as little as possible, so its build takes only this folder and doesn't depend on `words/`. For translators and for the tests both files are one: a key is only in one of them, and a language is written into both.

`NotesTest` holds this. `scripts/app-texts.py export <folder>` writes the areas as JSON, `import <folder> <language>` makes `values-<language>/strings.xml` for each of the two English files of what came back, and `changed <commit>` says whose English is another one since then.

## The languages

| Folder | Who gets the language |
|---|---|
| `src/debug/res/values-<language>`, `src/pageDebug/res/values-<language>` | only the test builds |
| `src/main/res/values-<language>`, `src/page/res/values-<language>` | everybody |

- **A new language goes to the first.** Some sentences protect somebody: what a yes allows, what can't be undone, whom a key belongs to. A person who speaks the language reads those before anybody relies on them.
- **`import <folder> <language> --for-people` moves it to the second.** From then on every import goes there.
- **The folders are the only list.** The build takes the languages of a package from them, and so do Android's page "App languages" and `scripts/check-app.py`.
- **A language that people have has every sentence.** `AppLanguageTest` names one that is missing. A language of the test builds may lag behind, and says the new sentence in English until the next import. So whoever adds an English sentence needs no translator.
- **`AppLanguageTest` also names,** for both, a sentence that the English hasn't (delete it in each language, too) and a form for a count that the language needs.

## from-the-iphone.json

The apps for Android and for the iPhone say the same thing in the same words. This file says for each sentence where the iPhone has it. One line for each, in the order of `strings.xml`, and those of `page/` at the end:

| Member | Meaning |
|---|---|
| `key` | our name of the sentence in `strings.xml` |
| `quantity` | only for a sentence with a count: `one` or `other` |
| `file` | the iPhone's file, below its repository. `null` if the iPhone has no such sentence |
| `iphone` | its sentence as a person reads it, with what is put in between braces. In Swift it can be built of several pieces |
| `same` | whether ours is the same, letter for letter. The names between the braces don't count, and `'` is the same as `’`: ours are all typographic, the iPhone has both |
| `why` | only when it isn't: the reason |

The tests write the sentences of the pages beside the core into `target/gradle/words/written/`, to be read by a person: `every-….txt` with all that a page can say, and for some of the pages one more file with a story.

### How the screens take the catalog, installing, connections, voice messages and calls

- **Installing a package** uses `InstallWords` with `Page.sheet` and `text` of `CatalogPage` (and `PackagePage.review` or `approvals` with `InstallWords.title(asked)`). `state` gives the lines of the sheet while it stands; `Reviewing` gives none because the review itself is on the page. `noYes` returns `null` for `NoYes.ReadingTicks` (the core says `ticksAllow` already says it, and the button needs no reason) and for `NoYes.AllowMoreAccess`, because the empty boxes say it: `accessTitle`, `moreLine` with `moreName` below it, and `accessAllow` for each of `Page.access`. The review of a package that a Fonso proposes is bound to its approval: where the design offers "This is part of a request" to go there, the label is `pkg_part_of_request`. `NoYes.FlowUpdate` and `NoYes.Incomplete` and the other counts carry numbers; package names, labels and the author's `Prose` stand as `Line.Own` or `“…”`, and `prose` is plain text, never Markdown, and `verbatim` keeps every line including empty ones so source code lines stay one for one. For ticks and what they allow, the sentences are those of an approval card (`ApprovalWords.ticks`, `ApprovalWords.forGood`, `ApprovalWords.computers`), and `cannotSign` sentences of `noYes` come from the same `Pale` and `OnlyNo` words.
- **A connection's title** comes in parts (`ConnectionWords.titleParts(title)`), which the screen puts together with `" · "` as the bridge's `Title` says. The same holds for `useTitleLines` and `useSubtitleLines`: their segments stand in one line separated by `" · "`. `preview` of a draft's `RuleSentence` starts with who may or may not do it and never puts a raw address, domain or action title outside `“…”`. `LacksAccess` has no name of its service inside it: the screen gives the service it has (such as `"Google"` and `"Gmail"`) or `null`, and the words never invent one. `waitsForCardLabel` and `openCardLabel` stand there only while `NeedsAccess.card` names one.
- **Voice messages:** `stripText` is what stands in the strip, `stripSpoken` what TalkBack says (with the time while it records), `primaryButton` and `secondaryButton` take the field (or the strip and its `offers`) and `openCard` gives the way to a spending-limit approval. `TapWords.end` already sends `Refused.Voice` to `VoiceWords.notBegun`, and `AppWords.lostRecordings` says how many voice messages would be lost on the leaving screen.
- **Calls:** `noticeText`, `noticeTitle` and `hangUpLabel` give the words of the phone's own notification, which `call/` takes from the same resources (`"Connecting…"`, `"Voice call"`, `"Hang up"`); the notification's timer is Android's own chronometer. `durationLine` and `bar` carry when they change next. A card of an ended call and its whole conversation ("Call · 6 min", "Call with Juniper", "Passed on to Juniper", "What was said on this call wasn’t kept.") already come as finished strings from `phone-chat`, so `words/` does not repeat them.
- **Sizes, money and percentages** go through `Sizes.kt` (`size`, `loaded`, `dollars`, `amount`, `percentUsed`, `wholePercent`, all already there). These pages only bring byte sizes (the bytes of a text, a file or what ticks sign, which go through `size`/`loaded`); money that a flow may spend stands in `Flow.more` as the computer's own words and is never rounded again.

`ListTest` holds the file and `strings.xml` together. **Whoever changes a sentence here changes its line there.** The iPhone's repository can test its own sentences against `file` and `iphone`: when one with `same: true` has changed there, it has to change here, too.
