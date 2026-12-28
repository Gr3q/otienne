# App purpose

## Problem

Feed readers often recreate the stress of an overflowing inbox:

- Unread counts create a sense of debt. Every number is a task you did not finish, and the number only goes up while you are away.
- A flat river of every recent article lets the noisiest publisher dominate attention.
- Managing subscriptions and filters is cumbersome; doing nothing makes the experience worse.
- The only actions are "read" and "unread". There is no clean way to say "I saw this and I never want to see it again" without pretending you read it.

The reference article, [Why people don't use RSS readers](https://dynomight.net/feed-readers/), frames this as *phantom obligation*. Its first law: **thou shalt not have unread counts**. It also argues for calm, menu-like browsing, lightweight triage, and curation that does not feel like homework.

## Product vision

**Calmfeed is a quiet, fast PWA reader for FreshRSS that behaves like a menu of interesting things, not a list of obligations.**

It gives you three honest actions on any article:

| Action | Meaning | What happens |
| --- | --- | --- |
| **Read** | "I'm interested." | Opening an article marks it read. It can be shown or hidden with the *Show read* view filter. |
| **Star** | "I love this / keep this." | The article appears on the Favourites page. |
| **Dismiss** | "Not for me." | The article disappears from every active list immediately and permanently, except the Dismissed page. It is not marked read. |

And leaving something unread is simply **read later**. There is no separate queue to manage.

Automatic tagging adds useful metadata without asking the reader to file anything. Tags can be tapped to explore a subject across all feeds.

You also control what appears, explicitly: switch between only unread and Show read, cap sources with **First X per feed**, keep a source out of Feed without unsubscribing, or open a single source in its **Source view**. Nothing is hidden without a control you set, and capped items stay unread and accessible.

## Target users

1. **The calm daily reader** — checks their feeds once or twice a day on a phone, dislikes backlog pressure, wants to skim, dismiss noise, and save a few things.
2. **The heavy self-hoster** — maintains FreshRSS, subscribes to many sources, cares about accurate tags, authenticated feeds, and full feed settings.
3. **The occasional reader** — opens the app after days or weeks away, needs to dip in without a wall of guilt, and benefits most from persistent dismissal.
