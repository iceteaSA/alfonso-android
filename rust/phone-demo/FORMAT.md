# An invented world to play

A world is a folder of files: invented computers, and what they answer. An app plays it in the place of real computers, so somebody without a computer can see and try the pages. This page describes format 3. The apps for the iPhone and for Android have a player each, and both must play a world alike. `check/` has a small world for that.

`index.json` names everything else. Every other file is the body of one reply or one notice, exactly as it comes over the wire, or one value of a list. A player hands the bodies to the app's own readers.

**A player never looks into a body.** What it has to know is in the index, or it's a mark that the file carries itself.

## Files

- A file whose name ends in `.json` is JSON in UTF-8. Marks are filled in, and moments are moved.
- Any other file is passed on byte for byte. This is for the few operations whose reply isn't JSON, such as `artifact.read_range` on the iPhone.
- The index names a file by its path in the folder, with `/` between the parts and the same capitals.
- A file that the index doesn't name is left alone. It's no mistake.

## The index

| Member | Meaning |
|---|---|
| `mark` | `alfonso-demo-world-v1`. It shows whether an app carries a world. |
| `format` | 3. It rises when a player has to be changed. |
| `starts_at` | The moment at which the story begins, in Unix milliseconds. |
| `still_at` | The moment of the story that a still picture shows, in milliseconds from the start. |
| `delay` | How long a reply needs to the phone, in milliseconds. |
| `clock` | `"own"` or `"now"`. See "The clock". |
| `moments` | The names of all members that hold a moment. |
| `names` | Operation and parameter: which parameter of an operation names one thing. |
| `computers` | In the order of pairing: `id` (what the index calls it), `key` (the public key), `name`, `box` (what the place service calls it). |
| `lists` | Computer, list and files: what stands in each list at the start. |
| `steps` | What happens, in the order of time. |
| `changes` | What comes of something that the person does. |
| `instead` | Which file takes the place of another one once a fact holds. |
| `posts` | What the person has posted before anybody looks: `computer`, `room`, `text`. The app gives them to itself as commands of the person. |

All of them are required but `lists`.

## How a call is written

A call is written as its operation, `fleet.status`, or as its operation and one thing, `ask.get ask_soup`. `names` says which parameter has the thing: `{"ask.get": "requestID"}`.

- If the parameter is a text, that's the thing. If it's a list with exactly one text, that text is the thing.
- In all other cases the call names nothing and is only its operation. That's so when the parameter is missing, when the list is empty, and when it has several entries.
- An operation that isn't in `names` never names a thing.

All other parameters are ignored, but for `when` and for the marks. **A computer always answers in full,** also when the app says what it has already. A page that is read with a claim is the same as one that is read without.

## Steps

A step happens at one `computer`, at the moment `at`, in milliseconds from the start. The steps stand in the order of `at`. Those with `at` 0 have happened before anybody looks.

| Member | Meaning |
|---|---|
| `reachable` | `false`: the computer falls silent, and all its open watches end. `true`: it can be reached. Before the first step that says so, it can't. |
| `restarts` | Only with `reachable: false`: it has said before that it restarts. Without it, it's a mistake. |
| `answers` | Call and file: from now on, this call gets this body. |
| `opens` | Call and files: from now on, a watch of this call begins with these notices. |
| `notices` | Call and files: the watches of this call that are open get these notices now, in this order. |

What a step doesn't name stays as it was. When a computer can be reached again, the app opens its watches anew, and `opens` has what they begin with. A watch without `opens` is one that the computer doesn't offer. With an empty list it's offered and begins without a notice.

## Changes

A line of `changes` says what comes of a call.

| Member | Meaning |
|---|---|
| `computer`, `call` | The call. |
| `when` | Parameters and values. The line fits only if the call has these parameters with these values. A parameter that isn't there isn't null. |
| `nth` | The line fits only the nth call, counted from 1. |
| `reply` | The answer. `null`: the service isn't ready, and nothing else happens. The member must be there. |
| `ends`, `makes` | The facts that don't hold any more, and those that hold from now on. |
| `adds` | List and files: these values are put at the end of the list. |
| `tells` | Calls: the open watches of these calls get now what a new one would begin with. |
| `then` | What follows after a while. |

**Which answer a call gets.** The first line of `changes` that fits counts. If none fits, `answers` has the body. If there's none either, the computer doesn't offer this.

**What `nth` counts:** every call of this operation and thing that reaches the computer, whatever its other parameters are and whichever line fits, also one whose reply is null. A call to a computer that can't be reached doesn't count.

### `then`

A list of `{after, ends, makes, adds, answers, opens, notices, tells}`, in the order of `after`. `after` counts in milliseconds from the change. The other members mean what they mean elsewhere.

- **One after the other.** A computer plays only one `then` at a time for the same call (operation and thing), whichever lines they stand in. The next one begins when the last entry of the one before has happened, and its `after` counts from that moment. So two answers in one chat never run through each other.
- **It goes on without anybody looking,** also when no watch is open and while the computer is silent.

## Lists

A list belongs to one computer and grows with everything that is added. Each of its files is one JSON value, for example one message. A list's name has only letters, digits, `_` and `-`.

**A value is filled in once, when it's added,** and never changes after that.

The values that `lists` names are filled in at the start, in their order, one list after the other: `@n` is the place, `@id` a new id, `@now` the start, `@count` is 0, and every parameter is null. They can't have `@list`.

A value that contains `@list` has the list as it was just before the value was added.

## Facts and stand-ins

The person makes *facts*, such as `ask_soup over`. **Before a player sends a file,** it looks into `instead`. If the file stands there with a fact that holds, the other file takes its place, and the player looks again with that one. If several facts hold, the first in the order of the names counts. This is so for all files that are sent: `answers`, `opens`, `notices` and `reply`. The values of a list are taken as they are.

A circle in `instead` is a mistake, even if its facts never hold at the same time.

## Marks

A mark is a text that stands for a whole value and is replaced, quotation marks included.

| Mark | Becomes |
|---|---|
| `"@count"` | How often something has changed at this computer: a number that goes up. |
| `"@now"` | The present moment of the world in Unix milliseconds. |
| `"@phone"` | The fingerprint of the phone in the invented account, or null before it has one. |
| `"@list.name"` | The whole list as a JSON array. |
| `"@n"` | In a value that is being added: its place in the list, counted from 1. |
| `"@id"` | In a value that is being added: a new id. |
| any other name, such as `"@text"` | This parameter of the call, as JSON. `"@answers.name"` is a member of a parameter. What isn't there is null. |

- **What is a mark:** a value that as a whole is `@` and names of letters (a to z, A to Z), digits, `_` and `-`, with one dot between two names. `"@oak, look here"` is a text and stays. The name of a member is never a mark.
- **What was filled in isn't looked at again.** If the person writes `@now`, it stays that.
- `@count`, `@now`, `@phone` and `@list.name` have this meaning everywhere, also if the call has a parameter of that name. With a second name they're ordinary parameters: `@count.x` is the member `x` of the parameter `count`. `@list` alone is the parameter `list`, and `@list.a.b` is a mistake, because a list's name has no dot. `@n` and `@id` have theirs only in a value that is being added. Elsewhere they're the parameters `n` and `id`.
- **`@id`** becomes `"demo-1"`, `"demo-2"` and so on. Each computer counts for itself, and each added value that contains `@id` gets one number. If it stands twice in one value, both are the same.
- **`@count`** goes up by one with each step at this computer, each line of `changes` whose `reply` isn't null, and each entry of a `then`.

**Whose parameters?** A reply, a list's value, a notice and a fact have those of the call that has made the change. In `then` they are those of the call that started it. A file that takes another one's place because of a fact has the fact's parameters as well, and these win. The files of `answers`, `opens` and `tells` have no parameters but those of facts. So the parameters of a call that only reads are never filled in.

## The order of things

**In one step, one change or one entry of `then`:**

1. `reachable`
2. `@count` goes up by one.
3. `ends`, then `makes`
4. `adds`
5. `answers` and `opens`
6. `notices`
7. `tells`
8. The reply is filled in.

Where the names of an object need an order (`adds`, `notices`, `instead`, `lists`), it's that of their bytes in UTF-8. The names in `tells` and all lists of files keep their own order.

**At one moment:** before a call or a watch gets its answer, everything has happened that was due up to that moment, itself included. What was due earlier comes first. At the same moment the steps come first, in their order, and then the entries of `then` in the order of their changes.

**A late look changes nothing.** If a player was asleep, it plays each thing at the moment at which it was due, and `@now` is that moment.

## The clock

The story begins at `starts_at` and goes on with the real time. All computers of the world have the same start.

- `"own"`: the world has a time of its own. Its present moment is `starts_at` and what has passed since. Nothing in the files is moved.
- `"now"`: the world begins at the present moment. When a player loads the files, it moves each moment once by the distance between `starts_at` and the present one.

What is moved is the value of each member whose name stands in `moments`, also if the value is a list and the moments stand directly in it:

- a whole number, as milliseconds,
- a text, as RFC 3339. It's written in UTC with `Z` and with as many digits after the seconds as it had before. Digits that don't fit are cut off, not rounded. Without digits it stays without.

A list that stands in such a list isn't touched. Anything else is a mistake, also as one entry of a list: `true`, `1.5`, `"yesterday"`.

`null`, a mark and an object are left alone. Members with other names are never touched, even if they look like a moment.

## Watches

A watch begins with `opens` and gets all later notices of its call in their order. It ends when the app ends it, when the computer falls silent, or when the demo is over.

`delay` belongs to replies: a player works a reply out at the moment of the call and hands it over `delay` later. If the computer falls silent in between, what a change does has happened, and its reply still arrives. The answer to a call that only reads may be lost. Notices come at once.

## A chat as one list

A chat is read with `session.chat_watch` and `session.chat_read`, and all apps keep it by one shared rule. That rule asks for more than a file can say by itself, so a chat has this form:

- **`names`** has `"session.chat_watch": "session"` and `"session.chat_read": "session"`.
- **One list for each chat** holds the finished entries. Each has `"rev": "@count"`, a stable `id` and `"place": "@id"`. Places are compared letter by letter, so the numbers of the ids need the same length: a list whose name comes first uses up the numbers with fewer digits.
- **`opens`** has two files for the chat's watch. The first is `{"log": "demo", "asOf": 0, "after": 0, "view": "full", "entries": "@list.name", "stretches": [{}]}`. The second is a notice with the entry `chat`, which says what the chat is doing, and with a step that is still running. Neither may stand in the list, because a value of a list never changes. `instead` chooses the second file by what has happened.
- **`asOf` and `after` are 0 everywhere.** The rule takes a notice only if its `after` is the last `asOf`, and no mark names the count of the change before. Only the `rev` of the entries decides what is newer.
- **Something new** is added to the list, and the watch is told (`tells`). It then gets both files again, which is right at any moment.
- **A growing reply** comes as `notices` with one entry: always the same `id`, `"state": "writing"`, more words each time, and a place behind all others, such as `z`. The finished entry has the same `id` and is added to the list.
- **The person's message** has `"id": "@clientMessageId"`. By this name the app finds the message that it has sent.
- **`session.chat_read`** gets the first file as a reply.

`alfonso/` has three chats of this form.

## Mistakes

A mistake in a world must show when it's loaded and never while somebody uses the app. These are mistakes:

- another `mark` or `format`, or a member that this page doesn't know,
- a file, a computer or a list that the index or a `@list` mark names and that isn't there,
- steps or entries of a `then` that aren't in the order of time,
- a call for one thing whose operation isn't in `names`,
- a file that ends in `.json` and isn't JSON, or a list's value that isn't JSON,
- a name in `moments` that no file has as a member, or a member with such a name whose value is a text, a number, `true` or `false` and isn't a moment,
- a circle in `instead`,
- `"reply": null` in a line that has other effects.

## Changing a world

`check/` is written by `make-check.py`, and `alfonso/`, the world that the apps show, by `make-world.py`. Each has a page of its own that says what it's for.
