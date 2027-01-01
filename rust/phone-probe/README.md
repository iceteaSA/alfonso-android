# phone-probe

The app without its screens: one process is one phone, and a script is its person. The work loop, the driver and the store are the app's own, unchanged. The program does what Kotlin does around them.

```
phone-probe [--log <file>] [--root <file> --keys <file>]
```

`scripts/build-probe.sh` builds it on a build server, as one file for Ubuntu 24.04 (x64). It leaves `target/probe/phone-probe` and `target/probe/phone-probe.sha256` there; the job has to name both in its option `return_paths`, or they stay on the server.

At `rdv.cortexkit.io` the program always uses CortexKit's built-in root and signed list to prove the account's signing key. An alternate service needs both `--root`, a JSON file with `key_id` and `public_key` (64 lowercase hexadecimal characters), and `--keys`, that root's signed key list. Supply both again when reopening the phone's folder. The newest list accepted under a root stays in the folder.

## The lines

One JSON object in each line, both ways.

- Each command has an `id`, a number of your own, and an `op`. It gets any number of `{"id": 1, "event": {…}}` and exactly one `{"id": 1, "ok": {…}}` or `{"id": 1, "error": {"code": "…", "message": "…"}}`. Compare the `code`; the `message` is for whoever reads your record.
- What nobody has asked for has no `id`. `{"event": {"page": {…}}}` comes each time a page has changed, and `{"event": {"chat": {…}}}` with what has changed in the open chat.
- Several commands can run at the same time.
- Every command takes `"timeout_ms"`. Without it, it's 115,000. When the time is over, the end is `{"code": "timeout"}`, with the last page in `page`. `leave` ends with `not_confirmed` instead, and the commands about a message say in `is` how it stands.
- A line that can't be read ends with `bad_request`, and is never quoted.
- **At the end of the input the program ends at once,** like an app that Android ends. The next run with the same folder goes on from there. `SIGKILL` is the same.
- **What stands in a chat comes only when the script asks for it,** with `words`. Without that, no line has a word of it, a path, a link or a file's name. The same holds for a step of the work and for the search. The other pages have the few words that they show: a question, and what a Fonso says of its work.
- The words of a pairing and the code of 12 digits come only as an event of their command. No token, key of the phone or code is in any other line, in `--log` or on standard error.

## The commands

### `open`

The first line of each run. `check` is what Android's check of the person will say before an approval that wants one: `yes` (if you say nothing), `no` (this phone can't check anybody) or `cancelled`.

```
> {"id":1,"op":"open","folder":"/home/customer/phone","check":"yes"}
< {"id":1,"ok":{"standing":"new","computers":[],"public_key":null,"page":{"page":"app",…}}}
```

`standing` is `new` (no account), `waiting` (another device has to approve it), `no_computer` or `ready`. `public_key` is the key by which the account's list knows this phone; there's none before the first `join`. `page` has the rest, for example `"signed_out":"device_removed"`. Errors: `folder`, `already_open`, and `cant_open_…` when the app can't open its own files.

The folder holds keys. Nothing but this program may use it, and only one process at a time.

### `join`

```
> {"id":2,"op":"join","account_id":"01J…","account_token":"…","signin_context":"…","device_name":"Test app","control_url":"https://rdv.cortexkit.io"}
< {"id":2,"event":{"code":"1234-5678-9012"}}
< {"id":2,"ok":{"public_key":"00ab…"}}
```

- The event comes only when another device has to approve this phone. The end comes after its yes or no.
- `signin_context` and `control_url` can be left out. The app keeps the address and the name for the next runs.
- When a request waits already, also from an earlier run, it's the same request, and the new token isn't used.
- After a run that was killed in the middle, a `join` with a new token gets the lost answer. It's the same phone with the same key.

Errors: `already_joined`; `no_connection`; `account_key_trust_required` (an alternate service needs its own trust files); `account_key_unproven` (the reply couldn't prove the account's key); `bad_token` (the token isn't one that names an account); `refused` (also when the token is for another account than `account_id`), `declined`, `in_another_account` (this phone's key still belongs to another account, or waits there), `account_not_active` and the other refusals of the account; `expired`.

### `pair` and `pair_confirm`

```
> {"id":3,"op":"pair","code":"ckpair:1/…","addresses":["127.0.0.1:7841"]}
< {"id":3,"event":{"words":["…","…","…","…"]}}
> {"id":4,"op":"pair_confirm","pair":3,"accepted":true}
< {"id":4,"ok":{}}
< {"id":3,"ok":{"computer":"home-pc","proof":"not_accepted:other","proof_accepted":false}}
```

- `addresses` are tried after those in the code, and from then on whenever a computer is looked for, also in the next runs. **A computer on this machine or in its private network is found again only by them** (or over the relay): this program has no networks of its own that it could tell the app.
- **The computer can be in another network.** When both are connected to the account's service, a pairing whose addresses all fail goes over the account's relay, and `addresses` can be left out. The first session goes the same way.
- `pair_confirm` waits until the phone asks for it, so it may come early.
- A computer that has paired this phone before can pair it again. When the phone still knows it, nothing new is saved, and the end is the same.
- `pair` ends after the first session with the computer, or 20 seconds after the pairing without one.
- `proof` is what the computer says about this phone: `accepted`, `not_accepted:` with a reason, or `not_known_yet`. This program has no proof, see below.

Errors of `pair`: `not_joined`, `busy` (another `pair` runs), and the ways in which a pairing ends with nothing: `not_ready` (the account's list of devices isn't there yet, and the code stays good; the program has waited ten seconds for it already), `not_in_account`, `not_a_pairing_code`, `newer_version`, `already_used`, `same_name`, `expired_before_words`, `expired_after_words`, `declined` (somebody said no on the computer or typed other words, or the words were right and the computer couldn't do it; only the computer says which), `not_confirmed`, `computer_offline` (it isn't connected to the account's service, and nothing has answered at the addresses; the code stays good), `no_network_path` (no way at all, not even over the relay; the code stays good), `didnt_finish`, `took_too_long`. Of `pair_confirm`: `no_such_pairing`.

### `compare` and `compare_confirm`

Pairing with a computer of the account without scanning anything: the person compares a code on the phone with the one on another computer.

```
> {"id":3,"op":"compare","computer":"home-pc","addresses":["127.0.0.1:7841"]}
< {"id":3,"event":{"code":"012 345","confirmer":"studio"}}
> {"id":4,"op":"compare_confirm","compare":3,"code":"012 345","same":true}
< {"id":4,"ok":{}}
< {"id":3,"ok":{"computer":"home-pc","proof":"not_accepted:other","proof_accepted":false}}
```

- **Begin on the other computer first,** or within two minutes. home-pc answers nothing at all before that, and the phone tries until its time is over.
- `computer` is the name in the account's list, see `account_computers` on the page `app`. The command waits until it's there. A paired computer isn't in it.
- `addresses` are as in `pair`.
- `compare_confirm` waits until the phone shows a code. `code` is the one that **the other computer** shows. With `"same":true` and another code than the phone's, nothing is said on the phone, and the error is `other_code`. With `"same":false` the person says that they differ.
- Both people have to say yes, in any order. `compare` ends after the first session with the computer, or 20 seconds after the pairing without one.

Errors of `compare`: `not_joined`, `busy`, and how it ends without a new computer. Each has `again`, the button that the person has: `back`, `try_again` or `check_again`.

| Error | Means |
|---|---|
| `didnt_match` | `"same":false` |
| `cancelled` | |
| `not_added` | declined on the other computer after the yes here, or the time was over |
| `no_connection` | home-pc never answered: nobody has begun, or it isn't reachable |
| `phones_not_accepted` | it was begun for the apps of computers only |
| `refused` | home-pc or the other computer said no before the yes here |
| `not_saved`, `failed` | the phone couldn't do it |
| `no_answer`, `stopped` | **home-pc may have added this phone.** `look_again` finds out |

Of `compare_confirm`: `no_such_pairing`, `other_code`.

### `look_again`

Asks a computer what became of a pairing that has ended with `no_answer` or `stopped`, or in the middle of which the program was killed. It pairs nothing anew.

```
> {"id":5,"op":"look_again","computer":"home-pc"}
< {"id":5,"ok":{"computer":"home-pc","proof":"not_accepted:other","proof_accepted":false}}
```

It waits until the computer is in `unfinished` on the page `app`. Errors: those of `compare`; mostly `not_added`, `no_answer` (it can't be reached just now), and `nothing_left` after a day.

### `offer`

A computer that this phone is paired with offers it others, after somebody has chosen them there. The command waits for the sheet and answers it.

```
> {"id":6,"op":"offer","accept":true,"computers":["home-pc","workshop"]}
< {"id":6,"ok":{"from":"studio","step":"over","computers":[{"name":"home-pc","state":"paired"},{"name":"workshop","state":"not_paired","why":"not_reached"}],"left_out":[]}}
```

- `computers` are the names that have to stand there, without the paired ones. With others the error is `other_computers`, and nothing was answered. Without `computers` it's whatever stands there.
- They're found by the addresses in the account's list or over the relay. Those of `pair` and `compare` don't count here.
- `state` is `paired`, `no_answer` (it may have added the phone, see `look_again`) or `not_paired` with `why`: `intercepted`, `not_in_account`, `paired_already`, `ran_out_of_time`, `not_allowed`, `phones_not_accepted`, `not_reached`, `failed`.
- `left_out` are keys that the account's list doesn't have. They're never paired.
- With `"accept":false` it ends with `{}`, and the computer hears it.
- **The phone begins to listen five seconds after it has connected,** and only in front. An offer that was made earlier in the same session still comes, one from before a new connection doesn't.

Errors: `not_joined`, `other_computers`, `ended` (its two minutes were over, or somebody has taken it back), `nothing_to_pair`.

### `show`

What the person looks at. It ends with the page.

```
> {"id":5,"op":"show","page":"home"}
> {"id":6,"op":"show","page":"bell"}
> {"id":7,"op":"show","page":"fonso","fonso":"Ada"}
> {"id":8,"op":"show","page":"question","question":"ask_1"}
> {"id":9,"op":"show","page":"approval","approval":"el_1","computer":"home-pc"}
> {"id":24,"op":"show","page":"chat","fonso":"Ada","words":200}
< {"id":5,"ok":{"page":"home","fonsos":[{"id":"agent-1","name":"Ada","is":"working","says":"…",…}],…}}
```

The pages `step` and `search` can be shown while they're open; their commands, further down, open them. A Fonso is named by its name or its id. The ids of questions and approvals stand in the rows of the bell. `computer` is needed only when two computers have an approval with the same id. `show` waits until a page names the Fonso or the approval.

`home`, `bell` and `app` are always kept up to date, whatever is shown. The page of a Fonso, a question, an approval or a chat is only while it's shown. So a chat is left with `show` for another page. More about it stands under "A chat".

### `state`

The page as it is now, by the same names, and `app` as well: which screen there is at all, and how joining, pairing and leaving stand. `not_shown` when it isn't there.

```
> {"id":10,"op":"state","page":"bell"}
< {"id":10,"ok":{"page":"bell","questions":1,"approvals":0,"notices":2,"nothing_waits":false,"silent":[],"rows":[…],…}}
```

On every page, `…_ms` is an age or a span in milliseconds, never a time of day. All other values are codes of the app or what a computer has said.

### `wait`

Ends as soon as the condition is true, also when it is so already. It's looked at whenever a page has changed, and nobody is asked for it.

```
> {"id":11,"op":"wait","page":"home","until":{"fonso":"Ada","is":"working"},"timeout_ms":20000}
< {"id":11,"ok":{"page":{"page":"home",…}}}
< {"id":11,"error":{"code":"timeout","message":"…","page":{"page":"home",…}}}
```

`page` says which page comes back. Without it, it's the one that the condition is about. These are all conditions:

| `until` | Means |
|---|---|
| `{"computer":"home-pc","stands":"answering"}` | or `connecting`, `updating`, `not_answering`, `refused` |
| `{"fonso":"Ada","is":"working"}` | or `idle`, `blocked`, `held` (it waits for a permission, or its chat hasn't started), `not_running`, `connecting`, `not_answering`, `updating`, `refused`, `not_read_yet`, `switching_to`, `switch_stuck`, `moving_to`, `moved_away`, `elsewhere`, `archived`, `unknown`, `unreadable` |
| `{"questions":1}` | exactly so many questions wait, without those that are kept for later |
| `{"approvals":0}` | the same for approvals |
| `{"standing":"no_computer"}` | the phone itself, with the words of `open` |

And these in a chat, which has to be open:

| `until` | Means |
|---|---|
| `{"chat":"Ada","shows":"in the garden"}` | a row has these words, also when the script hasn't asked for words. With `"kind":"words"` only rows of this kind count, so nobody finds their own message |
| `{"chat":"Ada","works":false}` | the Fonso has stopped: it doesn't work, no row still grows or runs, no message still waits for it, and its computer answers. Also `true` |
| `{"chat":"Ada","message":"8ec6…","is":"arrived"}` | a message stands like this: `on_its_way`, `waiting`, `taken` (the computer has it), `arrived` (the Fonso has it), `stopped`, `unknown` |
| `{"step":"Ada","complete":true}` | the open step is over, also one that ran on in the background, and all of it is here |
| `{"search":"Ada","complete":true}` | the search has its hits, and there can be none |
| `{"chat":"Ada","complete":true}` | everything that this part of the chat has is on the page, and its computer answers. The chat can still have older messages: see `above` |

`works: false` and `complete: true` are believed only when the page is what the computer has now: not for a chat from the last run until the computer has said everything, and not while the connection is lost. `works: false` also needs the end of the chat on the page (`below` is `whole`). After `go_to` an older message, it waits until the script scrolls back to the end.

A computer stands as the list of the paired ones says: `computers` on the page `app`, each with `name`, `stands`, `fonsos` (how many are there) and `proof` (what it says about this phone, `not_known_yet` until it has said something in this run). The pages come one after the other, so the home page that comes back can be a moment older.

### A chat

```
> {"id":6,"op":"show","page":"chat","fonso":"Ada","words":100}
< {"event":{"chat":{"fonso":"agent-ada","new":true,"changes":[],"facts":{"shows":"nothing",…},"rows":0}}}
< {"id":6,"ok":{"page":"chat","fonso":"agent-ada","facts":{"shows":"nothing",…},"complete":false,"rows":[]}}
< {"event":{"chat":{"fonso":"agent-ada","changes":[{"put":{"key":"m4#k0:passage","kind":"words","length":4,"words":"Some","grows":true},"after":"m3:person"}],"rows":5}}}
< {"event":{"chat":{"fonso":"agent-ada","changes":[{"grows":"m4#k0:passage","length":14,"more_may_come":true,"words":" pumpkins,"}],"rows":5}}}
> {"id":9,"op":"state","page":"chat","fonso":"Ada","words":100}
< {"id":9,"ok":{"page":"chat","fonso":"agent-ada","facts":{"shows":"chat","why":null,"above":"whole","below":"whole","works":false,"looking":"no","not_answering":false,"taking_in":false,"host_unknown":false},"complete":true,"rows":[{"key":"m1:person","kind":"person","length":25,"words":"What grows in the garden?","message":"m1","is":"arrived"},{"key":"m2#k0:passage","kind":"words","length":21,"words":"Sunflowers and beans."}]}}
```

- `words` is how many letters of each row come along, from its beginning. It stays until another page is shown, and `state` can name another number for once. `length` is always there and counts all letters.
- `level` is how much of the work is shown: `conversation`, `activity` (from the beginning), `work` or `everything`. It stays as it was last.
- `show` ends as soon as there is a page, and that can be an empty one. `wait` for `complete` before you read it.

The changes are to be done in their order: `put` with the row before it in `after` (`null` is the top) and, in `was`, the key of a row that goes for it; `replace`; `remove`; and `grows` for a text that has only become longer, with nothing but its new part in `words`. A word that is still being written isn't on the page. With `"new":true` all rows from before are gone. `goes_to` is where the page scrolls by itself: `"end"` or a row. `rows` is how many there are now.

`facts` comes when something of it has changed. `shows` is `nothing` (it's loading), `chat`, `no_messages`, `trouble` or `closed`, both with a `why`. `above` and `below` say whether the chat goes on there: `more`, `whole` or `unknown`. `not_answering` is the service that has the chats, after ten seconds. `looking` is about `go_to`.

The kinds of rows:

| `kind` | What it is |
|---|---|
| `person` | what the person has written, from whichever device, and the Fonso or at least the computer has |
| `own` | a message of this phone that isn't in its place yet, or was refused |
| `words` | what the Fonso says |
| `aside`, `thinking` | what it writes between its work |
| `stretch`, `call` | work that was done: a line for a whole stretch, or one step. `call` names it for the command `step`; `level` with `everything` shows each |
| `note` | a line of the app or a module |
| `arrivals`, `between_fonsos` | what has reached the Fonso from others |
| `question`, `answer` | a question to the person, with its id in `question` |
| `changes`, `pictures` | what the Fonso has sent |
| `now` | the Fonso works |

`person` and `own` have the id of the `message`, `is` as in the condition of `wait`, `why`, the computer's own `code`, and in `can` what the page offers for it: `take_back`, `send_again`, `delete`. `taking_back` has the name of the command by which a message is just being taken back from its computer, and `stays` why the last `delete` for a message of another device has come to nothing. `names` is what a row names, each with the `number` for `document` and a `kind`: `file`, `artifact`, `web`, `question` or `nothing`.

The commands below bring the chat to the screen by themselves when another page is shown.

### `write`

```
> {"id":5,"op":"write","fonso":"Ada","text":"Here is the garden","files":["/home/customer/photo 1.png","/home/customer/plan.txt"]}
< {"id":5,"event":{"message":{"id":"8ec6491f8c5a6ec3","is":"on_its_way"}}}
< {"id":5,"event":{"message":{"id":"8ec6491f8c5a6ec3","is":"taken"}}}
< {"id":5,"event":{"message":{"id":"8ec6491f8c5a6ec3","is":"arrived"}}}
< {"id":5,"ok":{"message":"8ec6491f8c5a6ec3","row":"8ec6491f8c5a6ec3:person"}}
```

- **From the first event on, the message goes,** also after a `timeout`, and after a `SIGKILL` in the next run. Its id stays the same there, so `wait` can go on with it. Before the first event nothing goes.
- The end comes when the Fonso has it. That can take as long as the Fonso works on something else, so give it time or don't wait for the end.
- Files alone are a message, too. Photos go as they are: this program can't make a smaller one.
- Several `write` at the same time go in the order of their lines.
- `waiting` has a `why`, for example `files` or `computer`.

Errors: `stopped`, with the reason in `why` (`paused`, `may_have_arrived`, `file` and more), the computer's own word in `its_code`, and the message in `message_id`: it stays in the chat, and the page offers something for it; `gone` (another command or device has ended it); `cannot_read_file` with the `number` of the file, counted from 0; `too_many`, `not_taken`, `too_large` and the app's other words for files that can't go; `no_computer`. A `timeout` has `message_id` and `is`; without a `message_id` nothing was sent.

### `speak` and `speech`

`speak` says something into the field of a chat. The program has no microphone, so the sound comes from a WAV file with 16,000 samples a second, 16 bits and one channel. From the held button on, everything is the app's own.

```
> {"id":5,"op":"speak","fonso":"Ada","file":"/home/customer/beans.wav"}
< {"id":5,"event":{"strip":"recording"}}
< {"id":5,"event":{"strip":"working"}}
< {"id":5,"ok":{"text":"Open the example project"}}
< {"id":6,"error":{"code":"nothing_said","message":"it isn't text","its_code":null}}
> {"id":7,"op":"speech","fonso":"Ada","do":"use"}
> {"id":8,"op":"speech","fonso":"Ada","do":"discard"}
```

- **`text` is everything that stands in the field then,** also from an earlier `speak`. Nothing is sent. The next `write` sends only its own words and leaves nothing of them there.
- `strip` is what stands in the place of the field: `recording`, `working`, `stopped` or `failed`.
- **What isn't text stays, and is offered,** also in the next run. Until somebody decides about it, the field has no place for another `speak`, which then ends with `strip_stands`. `speech` with `use` is "Use it" and "Try again", and ends like `speak`. With `discard` it's thrown away. Without anything there, it ends with `nothing_said`.
- After a `SIGKILL` the next run goes on by itself with something that was said less than an hour before. `speech` with `use` waits for its words then.
- A computer is asked for the text, and with a provider in the cloud that costs money. The same recording is paid for once.

Errors: `cannot_read_file`, `not_a_recording` (another kind of file), `strip_stands`, `records`, `gone` (somebody has thrown it away), `cut_off` and `app_ended`; and why there's no text, with the computer's own word in `its_code`: `spending_limit`, `stays_on_devices`, `no_engine`, `not_answering`, `not_offered`, `takes_long` and the app's other words. A `timeout` has the last `strip`.

### `call`

`call` calls a Fonso, up to the answer of the provider whose voice would speak, and hangs up at once. **The computer asks a real provider for it, and that costs money.** So it does nothing without `costs_money`, and no other command ever calls. The program has neither a microphone nor a connection: the offer that the provider gets is made up, and nothing is ever said.

```
> {"id":9,"op":"call","fonso":"Ada","costs_money":true}
< {"id":9,"ok":{"answered_by":"openai"}}
```

- It waits until the phone stands beside the Fonso's name: the computer is there and offers everything that a call needs.
- `answered_by` is `openai` or `google`, by the voices that the person has chosen on the computer. A provider can refuse the made-up offer. Then it ends with an error, and the way up to there has worked.
- **The computer hears of the end right behind it.** After a `SIGKILL` the next run tells it.
- A `timeout` hangs up, too.

Errors: `costs_money` (the line doesn't say that it may), `not_now` (another call is there, or the Fonso can't take one at the moment), and why there's no call: `spend_limit`, `voice_stays_home`, `computer_too_old`, `cannot_yet`, `could_not_start` and the app's other words. A `timeout` has in `call` how far it was: `not_begun`, `calling` or `ending`.

### `model` and `choose_model`

The panel beside the message field, with the model that a Fonso runs with, and the list behind it. It's closed again when the command ends.

```
> {"id":9,"op":"model","fonso":"Ada"}
< {"id":9,"ok":{"line":{"provider":"openai","model":"gpt-6.1-sol","name":"GPT-6.1 Sol","effort":"high","speed":"standard"},"can_change":true,"answered_by":null,"below":"nothing","list":"here","why_empty":null,"models":[{"provider":"openai","model":"gpt-6.1-sol","name":"GPT-6.1 Sol","current":true,"apart":null,"efforts":["low","high"],"default_effort":"high","speeds":["standard","fast"]},…]}}
> {"id":10,"op":"choose_model","fonso":"Ada","provider":"openai","model":"gpt-6.1-sol","effort":"low","speed":"fast"}
< {"id":10,"ok":{"line":{"provider":"openai","model":"gpt-6.1-sol","name":"GPT-6.1 Sol","effort":"low","speed":"fast"},…,"below":"from_the_next_message",…}}
```

- `model` ends when the computer has said everything anew. **Compare the ids.** A `name` can still be the id, because names come a moment later.
- `can_change` is `false` for a Fonso whose program chooses its model itself. Then `line` is the model that its chat names, or `null`.
- `below` is the quiet line of the panel: `nothing`, `from_the_next_message`, `apart` (what tells the model apart, which its row has, too), `room`, or why the last change came to nothing. `answered_by` is another model that answers in its place for now.
- `list` is `here`, `nothing_to_choose` or `failed`. `why_empty` is `pending`, `no_login_fits` or `switched_off`, when the computer has nothing to choose and says why.
- **`choose_model` really changes the model.** It taps as a person does: with an `effort` and a `speed`, that's two taps, and so two changes. What isn't named is what the app takes. When the Fonso has all of it already, nothing is sent.
- It ends when the computer's own details of the Fonso have the model. After a `timeout` with `"may_have_run":true`, look with `model` before you choose again.

Errors: `cannot_change`, `no_list`, `no_such_model`, `no_such_effort`, `no_such_speed`, `another_model` (somebody else was faster), and why the computer hasn't changed it: `not_from_the_phone`, `not_yet`, `has_a_new_chat`, `no_such_speed`, `no_such_model`, `moves`, `has_moved`, `refused`, `not_sent`, `storage` and `not_known` (the answer was lost; it's never sent again by itself).

### `stop`

Stops the reply that the Fonso is writing, as the held button in the field does.

```
> {"id":9,"op":"stop","fonso":"Ada"}
< {"id":9,"ok":{"was_running":true}}
< {"id":10,"error":{"code":"nothing_to_stop","message":"the page offers no reply to stop"}}
```

It names the reply that the page has, so it never ends the next one. `was_running` is `false` when that one was over already. `"stops":true` in the page's `facts` says that there's a reply to stop. What becomes of the words that were there already, the chat shows: `wait` for `works` to be `false`.

### `take_back`, `send_again` and `delete`

```
> {"id":7,"op":"send_again","fonso":"Ada","message":"6d84976e509ca1c7"}
> {"id":12,"op":"take_back","fonso":"Ada","message":"3cc787b6c89c1fc6"}
< {"id":12,"ok":{"message":"3cc787b6c89c1fc6"}}
< {"id":13,"error":{"code":"no_such_message","message":"the page has no message with this id"}}
```

`send_again` goes on like `write`. The other two end when the row has gone. After `take_back` the words and files of a message of this phone lie in the field again, as in the app. The next `write` sends only its own and leaves nothing of them there. A refused message of another device can only be taken back, and then it's gone everywhere.

**A message that waits at its computer, because the Fonso works, can be taken back and deleted, too,** if the computer offers it: then `take_back` and `delete` are in its `can`, and for a message of another device only `delete`. The computer has to let go of it first. Until that is certain, the row stays with `taking_back`, and the command doesn't end. After a `timeout` or a `SIGKILL` it goes on, also in the next run. A message from this phone that was let go while nobody waited is `stopped` with the `why` `taken_back`, and another `take_back` puts its words into the field.

Errors: `not_offered`, with how the message stands in `is`; `no_such_message`; `has_arrived` (the Fonso was faster); `not_taken_back` or, for a message of another device, `still_waits` and `cannot_be` (it goes on waiting); the app's words for "it wasn't done".

### `scroll`, `go_to` and `level`

```
> {"id":7,"op":"scroll","fonso":"Ada","to":"older"}
< {"id":7,"ok":{"new_rows":30,"above":"more","below":"whole","rows":60}}
> {"id":9,"op":"go_to","fonso":"Ada","message":"m20"}
< {"id":9,"ok":{"row":"m20#k0:passage"}}
> {"id":14,"op":"go_to","fonso":"Ada","row":"m20#k0:passage"}
> {"id":17,"op":"scroll","fonso":"Ada","to":"end"}
> {"id":8,"op":"level","fonso":"Ada","level":"activity"}
```

- `scroll` goes to `older` or `newer` messages and ends when more of them are there, or with no `new_rows` when there are none. `end` is "Back to newest messages". Rows that are far away go from the page meanwhile.
- `go_to` with a `message` wants the name that the chat's computer has for it. No row says it, so take it from the computer's own tools. With a `row` it only scrolls to a row of the page. Errors: `gone`, `failed`, `no_such_row`.
- `level` ends when the page shows the new level and is `complete`, but after one second in any case, for example when nothing in it changes or its computer is away.

### `commands`, `preview` and `run`

The commands with "/" that the computer's services have for a chat. `commands` lists them, `preview` says what one would do, and `run` does it.

```
> {"id":20,"op":"commands","fonso":"Ada","find":"summ"}
< {"id":20,"ok":{"commands":[{"service":"magic-context","command":"wrapup","title":"Summarize the history","summary":"…"}]}}
> {"id":21,"op":"preview","fonso":"Ada","command":"flush","values":{"count":20}}
< {"id":21,"ok":{"service":"magic-context","command":"flush","title":"…","values":[{"key":"count","kind":"number","value":"20",…}],"possible":true,"facts":[{"label":"…","text":"1,199 messages","tone":"neutral"}],"run":{"held":true,"checked":false},…}}
> {"id":22,"op":"run","fonso":"Ada","command":"flush"}
< {"id":22,"event":{"preview":{…}}}
< {"id":22,"event":{"run":{"is":"runs"}}}
< {"id":22,"ok":{"how":"applied","facts":[],"opens":null}}
```

- **`run` really runs it, once.** It presses as soon as the preview is there, also where a person holds the button or is checked. Android's check says what `open` has named in `check`. Look with `preview` first when you don't know what a command does. `run` in its answer says how it's pressed, and `null` that the app never runs it.
- `find` can be left out. `values` are only those that differ from the service's own: a number, a text, `true` or `false`, or the `value` of an option. `service` is needed only when two services have a command with the same id.
- The events of `run` say how it goes: `checks`, `reads_first`, `runs`, `waits_for_approval` (somebody has to approve it on the computer, for up to five minutes) and `looks_what_happened` (the answer was lost). Give it `"timeout_ms":340000` when it needs an approval.
- `how` is what the service has said: `applied`, `scheduled` (it takes effect with the next request) or `started`. When the history is being summarized, `summary` says how far that is.
- After a `timeout` with `"may_have_run":true`, and after a `SIGKILL`, nothing is sent again. The next run of this program finds out what became of it: `state` and `show` of the chat have it in `commands`, with the `end` of the last run, `open` for one that is still looked for, and the `summary` that goes on.

Errors: `no_commands` (nothing with these words after 20 seconds: the page doesn't say whether the chat has none or its computer is silent), `no_such_command`, `no_such_value`, `value_not_taken`, `needs_values`, `no_preview`, `only_a_preview`, `not_possible` with the service's `why`, `busy` (another run is out in this chat). `nothing_ran` with a `why`, for example `stale` (things have changed since the preview), `not_reached` or `said` with the service's `word`: surely nothing has run. `reply_not_ended`: it was to stop everything, and the Fonso's reply goes on, so run it again. `nobody_knows` and `other_word` don't say that: look at the Fonso before you run it again.

### `step`

Opens one step of the work over the chat, as a tap on its row does.

```
> {"id":7,"op":"step","fonso":"Ada","call":"m5#ccall_6000","words":200}
< {"id":7,"ok":{"page":"step","fonso":"agent-ada","call":"m5#ccall_6000","place":{"number":2,"of":2},"has_before":true,"has_next":false,"tool":"bash","is":"runs","failed":false,"whole":"not_stored","complete":false,"began_ms":4200,"in":{"kind":"command","command":{"lines":1,"bytes":4,"words":"make"},"folder":"~/garden","about":null},"out":{"is":"running","lines":2,"bytes":26,"earlier_bytes":0,"words":"bed 1 is wet\nbed 2 is wet\n"},…}}
> {"id":8,"op":"wait","until":{"step":"Ada","complete":true}}
> {"id":9,"op":"step","fonso":"Ada","to":"before"}
```

- `call` stands in the row. `to` goes to the step `before` this one or to the `next`.
- The end comes when the call was read once. A command that runs goes on: `{"event":{"page":{"page":"step",…}}}` comes at most four times a second while it prints, and `wait` for `complete` ends with it.
- `in` is what goes in, by its `kind`: `command`, `change`, `read`, `fields` or `arguments`. `out` is what has come out: `running` from the command itself, `stored` as the Fonso has read it. Of each text there are `lines` and `bytes`. `earlier_bytes` were printed before the first line that the phone holds. `out_bytes` is how large the output is while it isn't here.
- `words` of a long text are from its beginning. While a command prints, the page has its newest lines, and `from_line` says where they begin.
- `whole` is `reading`, `here`, `not_stored` (its result isn't stored yet) or `failed`. `end` has the `code`, the `signal` and `why` of a command, if the computer has said it.
- The chat goes on under it, so conditions about the chat hold as well. `show` the chat, or use another command in it, and the step is closed and the chat stands where it stood.

Errors: `gone` (the page of the chat has no such step), `no_such_step` (none on this side), `not_shown`, `closed`.

### `thread`

Opens the read-only conversation between two Fonsos, then scrolls to both ends
and closes it, leaving the chat open.

```
> {"id":7,"op":"thread","fonso":"Ada","other":"agent-moss","message":"pm_01"}
> {"id":8,"op":"thread","fonso":"Ada","row":"m5#ccall_6000","words":80}
< {"id":7,"ok":{"page":"thread","fonso":"agent-ada","other":"agent-moss","anchor":"pm_01","from_alternate":false,"messages":[{"id":"pm_01","side":"other","sent_at":1800000000000,"urgency":null}]}}
```

Use `row` to tap a chat card, or name `other` by id or name and pass the peer
`message` id. Without an id, or if that message is no longer there, the
conversation opens at the latest messages with a null `anchor`.
`messages` are oldest first, and `sent_at` is Unix milliseconds. Their text
comes only with `words`, the maximum letters per message. An empty answer is
successful with `messages: []`; a refusal is `refused`, not an empty page.
Other errors include `failed`, `no_thread`, `no_such_row`, `no_computer`, and
`busy` if a thread command is already reading. `from_alternate` says whether the
chat's computer had no messages and the other Fonso's computer was read instead.

### `search`

Finds messages of the chat by their words.

```
> {"id":7,"op":"search","fonso":"Ada","text":"pumpkin","words":40}
< {"id":7,"ok":{"page":"search","fonso":"agent-ada","state":"found","complete":true,"more":true,"hits":[{"number":0,"message":"m120","from":"fonso","at_ms":86400000,"length":12,"marks":1,"words":"w120 pumpkin"},…]}}
> {"id":8,"op":"search","fonso":"Ada","to":"more"}
> {"id":9,"op":"search","fonso":"Ada","hit":4}
< {"id":9,"ok":{"row":"m20#k0:passage"}}
> {"id":10,"op":"show","page":"search","fonso":"Ada"}
```

- `to` with `more` adds hits below those that are there. `hit` is the `number` of one: the chat goes to that message, and ends like `go_to`.
- **The hits stay under the chat.** `show` with the page `search` brings them back as they were. They go when the script scrolls to the `end`, when it shows the chat from the search, and when the chat is left.
- `marks` is how many places in the words were found.

Errors: `failed`, `not_available` (this chat can't be searched), `no_such_hit`, `not_shown`, `closed`, and those of `go_to`.

### `document`

Opens what a row names, as a tap on it does, and ends when all its bytes are on the phone.

```
> {"id":7,"op":"document","fonso":"Ada","row":"m1#k0:passage","number":0}
< {"id":7,"ok":{"kind":"text","size":14,"sha256":"b4ba…","file":"/home/customer/phone/cache/documents/b4ba…"}}
> {"id":10,"op":"document","fonso":"Ada","row":"m1#k0:passage","number":2}
< {"id":10,"error":{"code":"on_the_web","message":"it opens in the browser of the phone"}}
```

- `sha256` and `size` are those of the file that lies there now. Compare them with the computer's own.
- `kind` is what the app takes it for: `picture`, `markdown`, `text`, `change`, `pdf`, `video`, `app_package` or `other`.
- A document that the app is too careful to load by itself, because it's large, is loaded as after a tap.
- The document lies over the chat. The next command or condition in the chat closes it. `show` isn't needed for that.

Errors: `no_such_row`, `no_such_name`, `on_the_web`, `a_question`, `nothing` (no phone can open it), `no_computer`, `being_written`, `closed` (another page was opened meanwhile), `not_to_be_had`, and the reasons why a document isn't there (`gone`, `denied`, `too_large`, `not_reachable`, `not_offered` and more).

### `artifacts`

What a Fonso has made and what the person has notes on, as the tab "Artifacts" on its page shows it.

```
> {"id":7,"op":"artifacts","fonso":"Ada"}
< {"id":7,"ok":{"page":"artifacts","fonso":"agent-ada","is_there":true,"phase":"read","count":2,"has_more":false,"has_failed":false,"new_replies":[{"key":"review:rv_beds","title":"beds.md","kind":"markdown","notes":2,"open_notes":1,"at_ms":60000,"opens":"review"}],"recent":[{"key":"artifact:art_00000001","title":"Beds.png","kind":"picture","type":"PNG","bytes":412000,"at_ms":86400000,"opens":"artifact"}]}}
> {"id":8,"op":"artifacts","fonso":"Ada","to":"older"}
```

- It reads both lists of the Fonso's computer anew and ends when both are there. `to` with `older` goes on in the list that is open, and
  ends at once when `has_more` is `false`.
- `is_there` is `false` when the computer doesn't have these lists for this phone. In the app there's no tab then.
- `new_replies` are the reviews in which the Fonso has answered since their notes were on the screen of this phone. **This program never
  opens notes,** so each review with an answer is one.
- `type` is the short type of a file, and a link has a `host` instead. `opens` is `review` (the document with its notes), `artifact`,
  `web_page`, `web` or `nothing`. `without_notes` says why the notes of a review can't be shown: `code_change`, `no_question` or
  `unknown`.
- The list stays open, and is read again every half minute, until another page is shown.

Errors: `not_read`, with what is there in `page`; `not_shown` (for `older`, when no list of this Fonso is open); `closed` (another page was
opened meanwhile).

### `move`

Moves a Fonso to another of the person's computers, as the tab "Setup" on its page does it. `do` says what: `list`, `start`, `follow` or
`stop`.

```
> {"id":7,"op":"move","fonso":"Ada","do":"list"}
< {"id":7,"ok":{"page":"move","fonso":"agent-ada","row":"offered","computers":[{"member":"bbbb…","name":"home-pc","says":"can_take","can_be_chosen":true,"service":null,"last_answer_ms":null,"not_connected":false,"out_of_reach":"not_paired","waits_for":[]}],"picked":"bbbb…","start":null,"stop_failed":null,"move":null}}
> {"id":8,"op":"move","fonso":"Ada","do":"start","to":"home-pc","timeout_ms":340000}
< {"id":8,"event":{"move":{"page":"move",…,"start":{"to":"home-pc","is":"underway"},"move":null}}}
< {"id":8,"ok":{"page":"move",…,"start":null,"move":{"cut":"0001…","from":"studio","to":"home-pc","is":"moves","steps":[{"step":"gathers","mark":"runs","waits":null,"service":null},…],"stuck":null,"service":null,"stop":"nothing"}}}
> {"id":9,"op":"move","fonso":"Ada","do":"follow","timeout_ms":600000}
> {"id":10,"op":"move","fonso":"Ada","do":"stop","timeout_ms":340000}
< {"id":10,"ok":{"page":"move",…,"move":{"cut":"0001…","from":"studio","to":"home-pc","is":"stopped","why":"by_person","by":null}}}
```

- **`start` really starts the move, once.** It ends as soon as the computer has it. `to` is a name of the list or a `member`. The
  computer asks the person whether it's them before it starts or stops anything, for up to five minutes. **This program can't answer
  that:** without a stand-in for the person, both end with `couldnt_ask` or `declined`.
- `follow` ends when the move is over, with `is` in `move`: `moved` with its `losses`, or `stopped` with `why`. It waits for a move when there's
  none yet, also for one that another device starts.
- `stop` ends when the move has stopped. It waits as long as the page doesn't offer it, because nobody knows where the Fonso is.
- All but `list` have an event each time the page is another one. A step has a `mark`, `none`, `done`, `runs`, `waits` or `failed`, and
  in `waits` what it waits for.
- `out_of_reach` is `not_paired`, `maybe_not_paired` (a paired computer hasn't said its id yet), `too_old:` with the side that is too old, or
  `null`.
- After a `SIGKILL` nothing is sent again. The next `follow` finds what has become of a start.

Errors: `moves_already`, `failed`, `not_confirmed` and `no_other` (there's no list), `no_such_computer`, `cannot_take_it`, `changed` (what it
costs was another thing in the moment of the tap), `didnt_start`, `not_stored`, the codes with which the computer refuses, such as `busy` and `declined`, with
what they are about in `start`; for `stop` also `too_late`, `no_such_move` and `couldnt_ask`; `stuck`; `no_move`; `closed`. All have the page in `page`. A `timeout` has
it, too, and what has left goes on.

### `answer` and `decline`

They open the page of the thing, tap as a person does (some answers take two taps, with a pause), and end when the computer has recorded it.

```
> {"id":12,"op":"answer","question":"ask_1","option":"Garden"}
> {"id":13,"op":"answer","question":"ask_2","text":"On the roof"}
> {"id":14,"op":"answer","approval":"el_1","option":"allow"}
> {"id":15,"op":"decline","question":"ask_3"}
> {"id":16,"op":"decline","approval":"el_2"}
< {"id":12,"ok":{"end":"answered","by":"here"}}
< {"id":14,"ok":{"end":"allowed","by":"this_phone","outcome":null}}
```

- `"photos":["/home/customer/photo 2.png"]` go along with the answer to a question, in their order. The answer goes with all of them or not at all, and never with one that an earlier try has left there. One that isn't taken ends the command with its `number`, counted from 0: `not_a_photo`, `not_for_this_question`, `enough` (four are the most), `too_large`, `cannot_read_file`.
- The option of a question is its label. In an approval it's the id or the label.
- A form is sent as the Fonso recommends it: `answer` without `option` and `text`.
- An approval can have a text to read first, such as a mail that would be sent. `answer` opens it and says that its end was on the screen, and then it taps. **No word of the text is in a line or in the log:** the page `approval` only has `"text"`, which is `opening`, `here`, `read`, `failed` or `not_on_this_phone`. If it can't be opened, `answer` ends with `text_not_opened`, and `decline` still works.
- `decline` dismisses a question, and takes the first option of an approval that doesn't allow anything.

Errors: `already_settled`, with the end in `was`: somebody else was first; `no_such_option`; `text_not_opened`; `cannot_answer`; `phone_not_accepted`; `no_check` and `nothing_approved` (the check of the person said `no` or `cancelled`); `gone`; and the app's other words for "it wasn't done", among them a computer's own code.

### `ask_back`

Asks something back about a question, which stays open. It ends when the computer has recorded it.

```
> {"id":6,"op":"ask_back","question":"ask_1","text":"Do you mean this bed?","photos":["/home/customer/photo 2.png"]}
< {"id":6,"ok":{}}
```

Errors: `already_settled` with the end in `was`, `not_offered`, `gone`, those of photos, and the app's other words for "it wasn't done".

### `web_page` and `page_file`

An HTML file that a Fonso made, as the page of the web that it is. `web_page` opens the document, has its computer seal the page, and ends when it can be drawn. This program draws nothing.

```
> {"id":17,"op":"web_page","fonso":"Ada","path":"/home/ada/site/index.html"}
> {"id":18,"op":"web_page","question":"ask_1","artifact":"art_…"}
< {"id":17,"ok":{"address":"/index.html","network":true,"runs_fully":false,"files":[{"path":"index.html","mime":"text/html","size":612},…],"left_out":[{"path":"gone.css","reason":"missing"}]}}
> {"id":19,"op":"page_file","path":"/css/my%20style.css"}
< {"id":19,"ok":{"file":"/home/customer/phone/cache/documents/9f2c…"}}
```

- `files` is everything that the page can have.
- `path` of `page_file` is the path of the address as a web view asks for it: encoded, with its slash in front. The end comes when the whole file is there with the checksum of the page's list, and names where it lies. That's after 30 seconds at the latest.
- The document stays open until another page is shown. `page_file` always means the page that was opened last.

Errors of `web_page`: `no_page` (the document isn't HTML), the reasons why a page isn't shown (among them `session_unknown`, `not_connected`, `not_a_page`, `busy`, `not_accepted`, `other`), and those why a document isn't there (`gone`, `denied`, `not_reachable`). Of `page_file`: `not_shown`, `not_in_the_page`, `not_to_be_had`.

### `notices`

The notices of all computers, as the bell shows them. The page is open only as long as the command runs.

```
> {"id":17,"op":"notices","words":80}
< {"id":17,"ok":{"page":"notices","rows":[{"computer":"home-pc","id":7,"who":"fonso","from":"Ada","title":{"length":22,"words":"The delivery is waiting"},"text":null,"said":false,"urgent":false,"unread":true,"resolved":false,"attachments":[],"updated_ms":5000}],"more":false,"loading":false,"empty":false,"muted":0,"not_read":[],"open":null}}
> {"id":18,"op":"notices","open":{"computer":"home-pc","id":7}}
> {"id":19,"op":"notices","dismiss":{"computer":"home-pc","id":7}}
< {"id":19,"ok":{}}
```

- Without `open` and `dismiss` it ends when every computer that is there was read. `not_read` has the names of those that couldn't be.
- **A notice is named by its computer and its id.** Two computers count both from 1.
- `open` finds it on the older pages, too, and it counts as read from then on. The end is its row, with `body` (all of it), `created_ms` and `can_mute`.
- `dismiss` opens it and puts it away. **The end says that it's gone from the page, and not that its computer has heard it.** That comes a moment later, or as soon as the computer is there, also in the next run. So ask the computer with its own tools, and give it some seconds.
- `who` is `fonso`, `automation`, `app` (the computer itself) or `other`. `words` is how many letters of each text come along.

Errors: `no_computer` (none that is paired has this name), `gone` (the computer doesn't have the notice), `closed` (another `notices` has begun). As long as a computer can't be read, `open` and `dismiss` wait for it. A `timeout` has the page.

### `budgets`

Opens Budgets and waits for a computer's figures, or the page's reason it couldn't show them. `computer` names the source of the
reply; `totals_from` names the computers with amounts in it. The amounts are decimal strings in billionths of a dollar, or `null`
if nobody reported them. `sections` counts the rows of each section that the page shows, and `reached` counts the rows of reached limits.
The page stays open until it is closed or the phone goes somewhere else.

```
> {"id":20,"op":"budgets"}
< {"id":20,"ok":{"page":"budgets","computer":"home-pc","answers":true,"cannot_read":null,"totals_from":["home-pc"],"today_nanos":"25000000","month_nanos":"98000000","sections":{"about":1,"overall":1,"fonsos":3},"reached":0}}
> {"id":21,"op":"budgets","closed":true}
< {"id":21,"ok":{"closed":true}}
```

### `context`

Opens the Context tab of the named Fonso and waits for the readings to settle. `steps_stand` says how the list was read, `older` says
whether there are earlier steps and whether they can be loaded, and `fills` says what is known of how full the context is.
`used` and `cache.read` are fractions, where `1.0` means the whole.
`older:true` requests one page of older steps and waits for it. `closed:true` closes the tab instead of reading it.

```
> {"id":22,"op":"context","fonso":"Ada"}
> {"id":23,"op":"context","fonso":"Ada","older":true}
< {"id":23,"ok":{"page":"context","fonso":"ag_ada","computer":"home-pc","steps_stand":"current","unavailable":null,"fills":"measured","fills_failed":false,"total_tokens":14000,"window_tokens":100000,"used":0.14,"steps":381,"cache":{"read":0.85,"read_is_estimate":false,"busts":5,"steps":381},"older":"nothing","has_older":false}}
```

### `traffic`

Takes and clears the measurements since the previous `traffic`. Each ended question and each successful watch opening contributes once,
in the order measured by the driver. Notices are not counted. `computer` is the computer's number in this run of the driver;
`took_ms` is the elapsed time in the driver and `bytes` is the reply body as received, before a page reads it. A standing watch has
no reply body. The end is `answer`, `refused:<code>` or `none`. Only Spending Tracker calls include `params`; no response text is kept.

```
> {"id":24,"op":"traffic"}
< {"id":24,"ok":{"entries":[{"computer":1,"service":"astrocyte","operation":"usage.steps.subscribe","took_ms":15,"bytes":0,"end":"answer","params":{"harness":"pi","session":"chat"}},{"computer":1,"service":"astrocyte","operation":"usage.steps.context","took_ms":23,"bytes":41732,"end":"answer","params":{"harness":"pi","session":"chat"}}]}}
```

### `front`, `back`, `network`

```
> {"id":20,"op":"back"}
> {"id":21,"op":"front"}
> {"id":22,"op":"network","there":false}
< {"id":20,"ok":{}}
```

After half a minute in the back, the app closes its connections. `network` only tells the app what Android would tell it. It doesn't cut anything.

### `lock`, `unlock` and `presence`

`lock` and `unlock` say that the phone's screen lock is closed or open. A phone begins with an open one, and `front` and `back` don't change it: a locked phone is `locked` for the computers, whatever is in front.

`presence` says what the phone has last told each computer about where the person is.

```
> {"id":30,"op":"lock"}
> {"id":31,"op":"presence"}
< {"id":30,"ok":{}}
< {"id":31,"ok":{"computers":[{"computer":"home-pc","state":"locked","focus":null,"heard":"taken","code":null,"age_ms":180}]}}
```

- `state` is `active`, `background` or `locked`. `focus` is the id of the Fonso whose chat lies uppermost, only with `active`.
- `heard` is `on_its_way`, `taken`, `refused` (with the computer's word in `code`; it hears nothing more in this session) or `lost`.
- **It ends at once and waits for nothing,** so ask again until it says what you wait for. Another page or chat goes out after half a second, `background` and `locked` at once, and `active` again every 90 seconds.
- A computer stays in the list after its session has ended. One that was never told anything in this run isn't there: it has had no session, or doesn't offer `presence.report`.
- What the computer has made of it, only the computer knows: it tells no phone.
### `make_room`, `invite`, `remove`, `leave_room` and `end_room`

```
> {"id":24,"op":"make_room","title":"Release planning","fonsos":["Ada"],"open":false,"computer":"home-pc"}
< {"id":24,"ok":{"room":"rm_7","finished":true}}
> {"id":25,"op":"invite","room":"rm_7","fonso":"Ada"}
> {"id":26,"op":"remove","room":"rm_7","fonso":"Ada"}
> {"id":27,"op":"leave_room","room":"rm_7"}
> {"id":28,"op":"end_room","room":"rm_7"}
< {"id":29,"error":{"code":"invalid_state","message":"it wasn't done"}}
```

- **They do it on a real computer.** Ending a room can't be taken back.
- A Fonso is named by its name or its id, and the command waits until the phone knows it. `fonsos` and `open` can be left out. `computer` is needed only when several are paired.
- `finished` is `false` when the computer holds the change and brings it to the others by itself: the hub hasn't said yes yet. What becomes of it then, the computer knows and no page here says.
- After a lost answer the same tap goes again under the same id, for half a minute. Then the end is `maybe_arrived`: it may have been done. After a `SIGKILL` nothing goes out by itself any more.
- A computer that isn't connected to its hub yet refuses `make_room` with `invalid_state`. Nothing was made, so try again a little later.
- **There's no command for repairing a room.** It can keep a room on one computer for good.

Errors: `which_computer`, `not_sent` (surely nothing has happened), `maybe_arrived`, and the computer's own codes, for example `already_exists`, `unknown_member`, `terminal`, `forbidden`, `agent_unknown`, `title_empty`.

### `leave`

Takes the phone off the account.

```
> {"id":23,"op":"leave","timeout_ms":30000}
< {"id":23,"ok":{}}
< {"id":23,"error":{"code":"not_confirmed","message":"…","public_key":"00ab…","service_says":null}}
```

- **`ok` means: it isn't on the account's list.** It never comes when that isn't certain.
- `not_confirmed`: there was no connection, or no answer in the time. The next `leave` tries again, also in the next run. When that is no way any more, remove the key on the computer (`ck callosum devices remove <public_key>`). The phone hears of it, and a `leave` that still runs, or the next one, ends with `ok`.
- `maybe_listed`: a `join` never got its answer (killed, no connection), or nobody has confirmed that its request was withdrawn, and the program has no token any more. Either `join` again with a new token and `leave` then, or remove the key.
- It works in every state and also in the next run: `open` the same folder, then `leave`. After `not_confirmed` everything is as before. **So don't delete a folder before its `leave` has ended with `ok`** or its key was removed.
- A request that waits for approval is withdrawn. If somebody has approved it a moment before, the phone joins and then leaves. A `join` or `pair` that still runs ends with `leaving`.
- If the app was in the back, it comes to the front.

## The log

`--log <file>` adds the app's own record to the file: `core:` is the work loop, `net:` the driver and what the library says. Each line begins with the time in Unix milliseconds. Of a computer's key only the first four characters are there. Nothing of this program is in it.

## What it can't do

- **Prove that it's the genuine app.** No Android holds its keys. Pair it as what it is, a phone: `ck callosum pair --qr --class phone`. The computer takes a phone without a proof and lets it read `callosum.own_proof_read`, and nothing that modules offer to phones: the home page stays empty, every watch ends with `NotAllowed`, and `computers` on the page `app` says why in `proof`. A person of the computer can let a stand-in read all the same, with a permission group for it (Callosum's owner knows how). Allowing a request always needs the proof. (`--class app` is for the desktop app, and with it the names of the Fonsos are refused.)
- Sign in by itself, by mail, passkey, GitHub or Google. It gets the token and the context from you. Only the requests of these ways are left out; from the answer with the token on, everything is the app's.
- In a chat: open a photo or file that the person has sent. The core can do it, only the command is missing here. Open or fold a stretch of work: `level` with `everything` shows each step. Copy or share the output of a step: the page has as much of it as `words` says, from the lines that a screen would have.
- Say how many calls and bytes a chat has cost. The core doesn't count them. `--log` has a line for each call and watch, without bytes.
- Make a photo smaller for a model that takes only small ones. It goes as it is.
- Rooms have no page here, so nobody can read or post in one, and "do not disturb" has no `op`. Both are in the core. How a page shows a change of a room isn't tried either: that's a feature of the app, and this program has none.
- Approve other devices of the account.
- Pair a second computer with the name of a paired one, or remove one computer.
- Mute notices, or take a mute back. The page has it, only the command is missing here.
- Alerts. The Fonsos' pictures are fetched and drawn as in the app, into `cache` in the folder, and no line names them.
- Sleep like a phone. Its clocks stand still when the computer sleeps, and Android never freezes it.
- Notice that the core hangs. Then your commands end with `timeout`. After a panic in the core, its place is on standard error, `{"event":{"core_stopped":true}}` comes, all open commands end with `core_stopped`, and a new core begins. After three panics the program ends with 1.
