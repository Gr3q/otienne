> **Status:** Research report (2026-12-29) — cited evidence and proposals, not approved design direction. See [README](README.md) for the research index and the approved [Auth](../design/auth.md) / [Backend](../design/backend.md) docs for canonical behavior. Where a proposal conflicts with approved docs, the docs win.

# Feed formats, article identity, and HTTP fetching — standards research

- **Date:** 2026-12-29
- **Purpose:** cited findings on feed formats, stable article identity, content fields, and HTTP feed-fetching standards, to inform CalmColumn's canonical article/feed domain model and the backend contract.
- **Method:** every primary source below was fetched on 2026-12-29 (RFCs from rfc-editor.org as plain text; RSS Advisory Board, JSON Feed, W3C, opml.org, IANA pages over HTTPS). Quotes are verbatim from the fetched texts; section numbers refer to the cited document. Items marked **[R]** are recommendations (not from specs); items marked **[U]** are unverified or ambiguous.
- **Scope note:** this report is input material for canonical model discussion. Proposals below assume calm reader semantics (no user-visible unread counts, explicit refresh only); internal storage/use of counts is allowed.

---

## 1. Summary

1. **Every major format has an item identity field, but only Atom makes it mandatory and normatively stable.** Atom `atom:id` MUST NOT change across relocation, migration, syndication, republishing, export/import ([RFC 4287 §4.2.6]). RSS `guid` is optional and "aggregators must view them as a string" with no syntax rules ([RSS 2.0 spec]). JSON Feed `id` is required and readers "must discard" items without it ([JSON Feed 1.1]).
2. **Identity is per-feed scoped in practice.** Only Atom defines uniqueness and comparison rules across instantiations (char-by-char, case-sensitive, no dereferencing, §4.2.6.1). RSS/JF identity collisions across different feeds are possible; dedupe across feeds needs extra signals (link, title-hash) — no standard defines this. **[R]** Key durable reader state on `(feed identity, native item id, verbatim)`.
3. **Content shape varies more than identity.** RSS has one `description` that "can be the full content, a summary or some other form of excerpt at the publisher's discretion" (RSS Profile §5.2.1) plus the de-facto `content:encoded`; Atom has `summary` + typed `content` (text/html/xhtml/any MIME/out-of-line `src`); JSON Feed has `summary` + `content_html`/`content_text` (one required). The canonical model needs nullable summary/content slots and a declared content type.
4. **Fetching rests on plain HTTP caching:** conditional GET with `ETag`/`If-None-Match` (weak comparison) and `Last-Modified`/`If-Modified-Since` ([RFC 9110 §13.1]), `304` responses ([§15.4.5]), redirects ([§15.4]), `Retry-After` ([§10.2.3]), and content-coding negotiation ([§12.5.3]). JSON Feed explicitly tells readers to use Conditional GET. The RSS Advisory Board documents how publishers move feeds (301 + a bespoke `<redirect>` XML message).
5. **Media types:** `application/atom+xml` is IANA-registered ([RFC 4287 §7]); **`application/rss+xml` and `application/feed+json` are NOT in the IANA media-types registry** (verified against the full registry page on 2026-12-29), even though JSON Feed 1.1 recommends `application/feed+json`.
6. **Discovery is HTML-link based, not well-known-URI based.** RSS Advisory Board autodiscovery = `<link rel="alternate" type="application/rss+xml">` in `<head>`; JSON Feed defines the same pattern with `application/feed+json`; WebSub (W3C Rec, updated 2 June 2026) adds `rel="hub"`/`rel="self"` via HTTP Link headers or embedded `<link>` elements. No feed-related suffix exists in the IANA well-known URI registry (verified).
7. **OPML 2.0** is the de-facto subscription interchange (folder tree of `<outline>`; feeds use `type="rss"`, `xmlUrl`, `htmlUrl`, plus `title`/`text`). The canonical opml.org/spec2 page is JS-rendered; semantics here were verified from the official OPML-site subscription-list example — full normative text **[U]** partially verified (see §8).
8. **Fit for an explicit-refresh reader:** because the app only fetches on explicit refresh, polling-hint elements (`ttl`, `skipHours`) are mostly irrelevant; conditional GET remains valuable on each explicit refresh. WebSub requires an always-on callback URL and is future service-backend material at best.

---

## 2. Format inventory

| Format | Version | Governing document (fetched) | Status notes |
| --- | --- | --- | --- |
| RSS 2.0 | 2.0.11 (2009) | RSS Advisory Board, https://www.rssboard.org/rss-specification | "frozen at version 2.0.1… Subsequent work should happen in modules, using namespaces" (Roadmap) |
| RSS Best-Practices Profile | 1.0 (2007) | https://www.rssboard.org/rss-profile | Recommendations (RFC 2119 keywords) clarifying RSS 2.0 practice; authoritative secondary source |
| Media RSS | 1.5.1 (2009) | https://www.rssboard.org/media-rss | RSS 2.0 namespace module, rights moved to RSS Advisory Board in 2009 |
| Atom 1.0 | RFC 4287 (Dec 2005) | https://www.rfc-editor.org/rfc/rfc4287 | IETF Standards Track; IANA `application/atom+xml` |
| Feed Paging/Archiving | RFC 5005 (Sep 2007) | https://www.rfc-editor.org/rfc/rfc5005 | Atom link relations `first/last/previous/next/prev-archive/current` |
| JSON Feed | 1.1 (2020) | https://jsonfeed.org/version/1.1 | v1.0 deprecated `author`→`authors`; mapping doc: https://jsonfeed.org/mappingrssandatom (fetched) |
| OPML | 2.0 | http://opml.org/spec2 (canonical; JS-rendered). Official example: https://opml.org/examples/subscriptionList.opml | **[U]** full spec text not machine-verified this session |
| RSS 1.0 (RDF) | 1.0 | http://purl.org/rss/1.0/ (referenced from RSS Board "Other Formats") | Not fetched in depth; its `content:` and `dc:` modules are what RSS 2.0 feeds reuse |
| WebSub | W3C Recommendation **2 June 2026** (was 23 Jan 2018) | https://www.w3.org/TR/websub/ | Updated Recommendation adds XSS mitigations in Security Considerations |
| Content module | draft 2.01 (2002) | http://purl.org/rss/1.0/modules/content/ (fetched via web.resource.org mirror) | Defines `content:encoded`; section 1 approved, section 2 draft |
| Dublin Core module | 1.4.1 (2000) | http://purl.org/rss/1.0/modules/dc/ | Defines `dc:creator`, `dc:date`, `dc:subject`, … |
| HTTP semantics | RFC 9110 | https://www.rfc-editor.org/rfc/rfc9110 | Validators, conditional requests, redirects, Retry-After |
| HTTP caching | RFC 9111 | https://www.rfc-editor.org/rfc/rfc9111 | Cache-Control, heuristic freshness |
| stale-while-revalidate / stale-if-error | RFC 5861 (2010) | https://www.rfc-editor.org/rfc/rfc5861 | **Not** folded into RFC 9111 (`grep` of 9111: 0 matches) |
| Web linking | RFC 8288 (fetched) | https://www.rfc-editor.org/rfc/rfc8288 | Generic `Link` header/`<link>` semantics; superseded RFC 5988 (WebSub cites 5988) |
| Well-known URIs | RFC 8615 (fetched) | https://www.rfc-editor.org/rfc/rfc8615 | Mechanism exists; no feed suffix registered (see §6.2) |

Other historical/adjacent formats observed but not deep-dived: RSS 0.9x/0.92 (RSS Board archive), AtomPub RFC 5023 (publishing protocol, out of scope for a reader), rssCloud (RSS Board element; superseded in practice by WebSub for JSON Feed/Atom hubs).

---

## 3. Item / entry identity

### 3.1 RSS 2.0 `guid`

Facts ([RSS 2.0 spec, `<guid>`; RSS Profile §4.1.1.20.6]):

- `guid` is **optional**; "guid stands for globally unique identifier. It's a string that uniquely identifies the item. When present, an aggregator may choose to use this string to determine if an item is new."
- "There are no rules for the syntax of a guid. Aggregators must view them as a string. It's up to the source of the feed to establish the uniqueness of the string."
- `isPermaLink` "is optional, its default value is true." When true (or omitted), "the reader may assume that it is a permalink to the item, that is, a url that can be opened in a Web browser, that points to the full item described by the `<item>` element." When false, "the guid may not be assumed to be a url, or a url to anything in particular."
- Profile recommendation: "A publisher should provide a guid with each item"; false-guids may use "any syntax… such as the Tag URI scheme… RFC 4151".
- Main-spec Comments section: "In all cases, it's recommended that you provide the guid, and if possible make it a permalink. This enables aggregators to not repeat items, even if there have been editing changes."

Implications (observed): a guid may be (a) a permalink URL, (b) any opaque string, or (c) absent. Nothing forbids a publisher from changing a guid for the "same" article, and nothing requires guids to be unique *across* feeds.

### 3.2 Atom 1.0 `atom:id`

Facts ([RFC 4287]):

- §4.1.2: `atomEntry` requires `atomId` (and `atomTitle`, `atomUpdated`).
- §4.2.6: "The 'atom:id' element conveys a permanent, universally unique identifier for an entry or feed. Its content MUST be an IRI… Atom Processors MUST NOT assume it can be dereferenced."
- §4.2.6: "When an Atom Document is relocated, migrated, syndicated, republished, exported, or imported, the content of its atom:id element MUST NOT change… revisions retain the same content in their atom:id elements. It is suggested that the atom:id element be stored along with the associated resource."
- §4.2.6 lists a SHOULD normalization strategy for *generators* (lowercase scheme/host, minimal percent-encoding, no dot-segments, NFC/NFKC, etc.).
- §4.2.6.1 Comparing: "Processors MUST compare atom:id elements on a character-by-character basis (in a case-sensitive fashion). Comparison operations MUST be based solely on the IRI character strings and MUST NOT rely on dereferencing."
- §4.2.11 `atom:source`: when an entry is copied between feeds, the source feed's metadata SHOULD be preserved inside the entry.
- §8.4 Spoofing: "Atom Processors should be aware of the potential for spoofing attacks where the attacker publishes an atom:entry with the atom:id value of an entry from another feed, perhaps with a falsified atom:source" — a security caution relevant to any cross-feed merge by id alone.

Implication: Atom gives the strongest identity contract (mandatory, stable, comparison rules), but comparison is intentionally naive string equality — normalization is the *publisher's* job, so readers must not normalize when comparing (or they risk merging distinct ids).

### 3.3 JSON Feed 1.1 `id`

Facts ([JSON Feed 1.1]):

- "`id` (required, string) is unique for that item **for that feed** over time. If an item is ever updated, the `id` should be unchanged. New items should never use a previously-used `id`. Ideally, the `id` is the full URL of the resource described by the item, since URLs make great unique identifiers."
- "any `item` without an `id` must be discarded… Without unique identifiers, it's impossible to reliably refer to a given item and its changes over time, and this is terrible for user experience and becomes a source of bug reports to you. (Your users will complain of 'reruns.')"
- "If an `id` is presented as a number, a JSON Feed reader should coerce it to a string. If an `id` is blank or can't be coerced to a valid string, the `item` must be discarded."
- Related: `url` is "the permalink… should be present regardless"; `external_url` is for linkblogs ("links to the thing you're talking about"). Mapping doc: RSS `guid` → JF `id`; "`url` must be a permalink".

Note the deliberate scoping: "unique … for that feed" — JSON Feed does not promise global uniqueness.

### 3.4 Feed-level identity

Facts:

- Atom §4.1.1: feed MUST contain exactly one `atom:id`; SHOULD contain one `atom:link rel="self"` — "This is the preferred URI for retrieving Atom Feed Documents representing this Atom feed"; MUST NOT contain more than one `rel="self"` link (per the §4.1.1 list). The feed `atom:id` is likewise permanent across moves (§4.2.6).
- RSS 2.0 has **no** native self-URL element; the RSS Profile §5.1.1 recommends `atom:link rel="self"` in the channel ("makes it more portable, self-contained, and easier to cache").
- JSON Feed: `feed_url` "serves as the unique identifier for the feed" (optional but "strongly recommended").
- RSS item `link` / Atom `rel="alternate"` / JF `url` point to the article's web page — that is a display target, not a stable identifier.

### 3.5 Canonical link vs item id

- None of RSS 2.0 / Atom 1.0 / JSON Feed 1.1 defines an HTML `rel="canonical"` concept inside the feed; canonicalization of article URLs is a publisher-HTML concern (WHATWG HTML `link rel=canonical` — not fetched this session **[U]**). **[R]** Treat the feed-provided permalink as the canonical URL for reader purposes; if HTML later gets fetched (full-content extraction), `rel="canonical"` can refine it, but must never replace the native item id for state.
- Atom link relations are registered IANA names ([RFC 4287 §4.2.7.2, §7]); `rel="self"`, `rel="alternate"`, `rel="enclosure"`, `rel="related"`, `rel="via"` are the ones feeds use in practice.

### 3.6 Republication / syndication signals

Facts:

- RSS `<source url="…">`: "Its value is the name of the RSS channel that the item came from… The purpose of this element is to propagate credit for links" ([RSS 2.0 spec]; Profile §4.1.1.20.9: "indicates the fact that the item has been republished from another RSS feed").
- Atom `atom:source` preserves the *origin feed's metadata* inside a copied entry ([RFC 4287 §4.2.11]).
- These are advisory metadata; no spec defines cross-feed dedupe of syndicated copies.

### 3.7 Recommendations for durable identity **[R]**

1. **Identity tuple:** article key = `(feed account/feed id, native id string stored verbatim)`. Store `native_id` exactly as parsed; do not trim, case-fold, percent-decode, or resolve relative IRIs for the id (RSS guids may even be non-URL junk; Atom comparison is char-by-char).
2. **Never key durable state (dismissed / read / in-progress / starred / position) on URLs.** URLs change (redirects, publisher CMS migrations); `isPermaLink="true"` guids *are* URLs but even then only "may be assumed" to be permalinks. Keep URL columns as display/fallback data, updated on refresh.
3. **Fallback chain when a format gives no id** (RSS item without guid — allowed): derive a deterministic local id, e.g. hash of (feed id + normalized link, falling back to title+pubDate). Mark such articles as "weak identity" so a later publisher-added guid can promote/merge them. This is a design decision to record.
4. **Cross-feed dedupe is optional product behavior, not identity:** match on permalink equality after URL normalization (scheme/host case, fragment drop) and only merge *presentation*, never merge state of two distinct native ids without an explicit rule. Mind RFC 4287 §8.4 spoofing: same id in two feeds is an attack vector, so id-sharing alone must not merge anything.
5. **Updated entries keep identity:** re-parse on refresh matches by native id; if `updated`/`date_modified`/content changed, update content fields but never create a new article row (this preserves reading progress per the corpus rule "restore as you left it").

---

## 4. Content model

### 4.1 Field mapping (verified from specs)

| Canonical slot | RSS 2.0 (+profile) | Atom 1.0 (RFC 4287) | JSON Feed 1.1 |
| --- | --- | --- | --- |
| Item id | `guid` (opt.; `isPermaLink` dft true) | `atom:id` (**required**) | `id` (**required**, string) |
| Permalink / article URL | `link` | `atom:link rel="alternate"` (dft rel) | `url`; `external_url` for linkblogs |
| Title | `title` (plain text; item needs title or description) | `atom:title` Text construct (**required**) | `title` (opt., plain text) |
| Summary | `description` ("full content or a summary … at the publisher's discretion", Profile §4.1.1.20.4; HTML-escaped) | `atom:summary` Text construct | `summary` (plain text) |
| Full content | `content:encoded` (Content module; HTML-escaped/CDATA) | `atom:content` type `text`/`html`/`xhtml`/MIME; or `src` out-of-line | `content_html` and/or `content_text` (≥1 required) |
| Author(s) | `author` (email "(Name)") or `dc:creator` (name; repeatable) | `atom:author` Person construct (name req.; `uri`,`email` opt.); inherits from feed if absent | `authors[]` `{name,url,avatar}`; item-level overrides top-level (`author` deprecated) |
| Published date | `pubDate` (RFC 822; 4-digit year per Profile) | `atom:published` (RFC 3339 Date construct; "an instant… early in the life cycle") | `date_published` (RFC 3339) |
| Updated date | (none per item; channel `lastBuildDate`) | `atom:updated` (**required**; "most recent instant… modified in a way the publisher considers significant") | `date_modified` (RFC 3339) |
| Language | channel `language` (RSS/HTML codes) | `xml:lang` attribute on any element | `language` (RFC 5646), feed + per-item |
| Categories | `category` (+`domain` attr; repeatable) | `atom:category` `term`(req)/`scheme`/`label` | `tags` (array of strings) |
| Enclosure | `enclosure` `url`/`length`/`type` (all required; Profile: ≤1 for compatibility) | `atom:link rel="enclosure"` `href`/`type`/`length` | `attachments[]` `{url, mime_type, title?, size_in_bytes?, duration_in_seconds?}` (multiple OK) |
| Images | none per item natively; `media:content`/`media:thumbnail` (Media RSS 1.5.1); channel `image` | none per item natively (use (X)HTML `img` or Media RSS in RSS-namespace extensions) | `image`, `banner_image`; feed `icon`, `favicon` |
| Origin feed (syndicated) | `source url="…" (title)` | `atom:source` (feed metadata inside entry) | — |
| Feed title/site | channel `title`, `link`, `description` | feed `title`, `subtitle`; `link rel="alternate"` | `title`, `home_page_url`, `description` |
| Feed self URL | via `atom:link rel="self"` (Profile §5.1.1) | `atom:link rel="self"` (SHOULD) | `feed_url` |
| Feed icon/avatar | channel `image` | `atom:icon`, `atom:logo` | `icon`, `favicon` |
| Update push | `cloud` (rssCloud) | `atom:link rel="hub"` (by extension) | `hubs[]` `{type,url}` ("rssCloud" or "WebSub") |
| Pagination | (none; convention: window of latest items) | RFC 5005 `next/previous/first/last/prev-archive/current` | `next_url` ("must not be the same as `feed_url`… to avoid infinite loops") |
| Feed end-of-life | — | — | `expired` (boolean) |

### 4.2 Text vs HTML handling

Facts:

- RSS `description`: "HTML markup must be encoded as character data either by employing the HTML entities &lt; and &gt; or a CDATA section" (Profile §4.1.1.20.4). "The description must be suitable for presentation as HTML." Elsewhere, HTML-in-other-elements is ambiguous; Profile §3.1 documents erratic aggregator behavior and recommends hex character references (`&#x26;`, `&#x3C;`, `&#x3E;`) for plain-text elements. **This ambiguity means the canonical model must treat RSS non-description fields as plain text first, with pragmatic fallbacks.**
- Atom §3.1: Text constructs (`title`, `summary`, `rights` etc.) are `type="text"` (default; no child elements), `"html"` (entity-escaped HTML string), or `"xhtml"` (inline XHTML with a required single XHTML `div` wrapper per §3.1.1 examples). `atom:content` (§4.1.3) additionally allows any non-composite MIME type and out-of-line `src` ("If the 'src' attribute is present, atom:content MUST be empty… Atom Processors MAY use the IRI to retrieve the content and MAY choose to ignore remote content").
- JSON Feed: "the only place HTML is allowed in this format is in `content_html`"; `title`, `summary`, `content_text` are plain text ("not HTML").

Implications **[R]**: the canonical model should store `(content_html | content_text | none)` + a provenance of which format field it came from, plus a separate always-plain-text summary. Keep the raw escaped/typed source value if re-derivation (e.g., sanitizer policy changes) should be possible.

### 4.3 Media, images, attachments

Facts:

- RSS `enclosure`: required `url` ("must be an http url"), `length` (bytes; 0 when unknowable per Profile), `type` (MIME). Profile documents real-world disagreement about multiple enclosures per item.
- Media RSS 1.5.1: `media:group` groups `media:content` objects; `media:content` has 14 attributes (`url`, `fileSize`, `type`, `medium` = image|audio|video|document|executable, `isDefault`, `expression` = sample|full|nonstop, `bitrate`, `framerate`, `samplingrate`, `channels`, `duration`, `height`, `width`, `lang`); `media:thumbnail url/width/height/time` gives representative images ("in order of importance"); plus `media:title`, `media:description`, `media:credit`, `media:license`, etc.
- Atom: enclosures are `link rel="enclosure"`; images only inside (X)HTML content.
- JSON Feed: item `image` ("main image… a hint to the feed reader that this is the main, featured image"), `banner_image`, feed `icon`/`favicon` — explicitly "Feed readers should not have to search and scrape to guess at these things".
- Attachment parity mapping (official mapping doc): RSS `enclosure` ↔ JF `attachments` ↔ Atom `rel="enclosure"`; JF adds `title` and `duration_in_seconds`.

**[R]** Canonical attachments: `{url, mime_type, size_bytes?, duration_s?, kind?, is_primary?, thumbnails[]}`; canonical preview image slot fed by (priority): JF `image`/`banner_image`, first `media:thumbnail`/`media:content medium="image"`, first `<img>` in content HTML. First-enclosure auto-download behavior belongs to podcast use cases, not article reading.

### 4.4 Dates

Facts:

- RSS: RFC 822 dates ("Sat, 07 Sep 2002 00:00:01 GMT"), two- or four-digit year (four preferred per spec; Profile: "should use a four-digit year"; military zones "are specified incorrectly and should not be used"; tested-good forms all UTC).
- Atom §3.3: Date constructs MUST be RFC 3339 `date-time` with uppercase `T` and uppercase `Z` when no numeric offset.
- JSON Feed: RFC 3339 (e.g. `2010-02-07T14:04:00-05:00`).
- JF guidance for malformed dates: "You might substitute the date the reader parsed it" — pragmatic fallback is sanctioned by the spec.
- Atom distinguishes `published` ("early in the life cycle") vs `updated` ("modified in a way the publisher considers significant"; "Publishers MAY change the value… over time").

**[R]** Store `published_at` (nullable) and `updated_at` (nullable) as instants; sort by published-then-fallback (parse-fetched-at); expose `updated_at` only as quiet "edited" metadata if desired. Two-digit years and non-UTC offsets must be tolerated on parse.

### 4.5 Authors, language, categories

Facts:

- RSS Profile §5.3.1 (`dc:creator`): "The value of the dc:creator element is less restrictive than the author element, which must contain an e-mail address… The same item should not include both elements." Repeatable.
- Atom Person construct (§3.2): `atom:name` (required content), `atom:uri`, `atom:email`; feed-level authors apply to entries lacking their own (§4.1.1 rule: feed MUST have an author unless every entry has one).
- JF: `authors[] {name,url,avatar}`; "Feed readers should always prefer `authors` if present."
- Language: RSS channel `language`; Atom `xml:lang` per element; JF RFC 5646 `language` at feed and item level.
- Categories: RSS `category[@domain]` (slash-delimited taxonomy strings), Atom `category[@term/@scheme/@label]`, JF free-form `tags`. Atom §4.2.2: "This specification assigns no meaning to the content" — categories are informational only. (Design proposal: tags are out of initial scope; store-raw-or-drop is a product decision.)

### 4.6 Relative URL resolution and base URIs

Facts:

- RSS Profile §4.1.1.20.4: "The description should not contain relative URLs, because the RSS format does not provide a means to identify the base URL of a document. When a relative URL is present, an aggregator may attempt to resolve it to a full URL using the channel's `link` as the base." (De-facto convention; no normative base mechanism in RSS 2.0.)
- Atom §4.2.7.1 etc.: link/content IRIs are IRI *references*; §4 (common attributes): "Any element defined by this specification MAY have an xml:base attribute… establishing the base URI (or IRI) for resolving any relative references found within the effective scope of the xml:base attribute."
- XML Base (W3C Rec 28 Jan 2009, fetched): element base URI = own `xml:base`, else nearest ancestor's, else document entity's (the retrieval URI); RFC 3986 reference-resolution applies.
- JSON Feed: all URLs are JSON strings; implicitly absolute-URL conventions; spec says `id` "ideally… the full URL".

**[R]** Resolve every feed-relative reference (link, enclosure, media URLs, `xml:base`-scoped content URLs) at ingest against the applicable base (entry/feed `xml:base` for Atom; feed retrieval URL or channel `link` fallback for RSS) and store absolute URLs. Also resolve HTML-relative URLs inside content HTML against the article permalink — that is a pragmatic convention (not in any fetched spec) **[U]** but is what rendering requires.

### 4.7 Security and sanitization

Facts:

- RFC 4287 §8.1: "(X)HTML… Many elements… are considered 'unsafe'… Atom Processors should pay particular attention to the security of the IMG, SCRIPT, EMBED, OBJECT, FRAME, FRAMESET, IFRAME, META, and LINK elements… (X)HTML can either directly contain or indirectly reference executable content."
- RSS/Atom/JSON all permit attacker-controlled URLs and markup; JSON Feed confines HTML to `content_html`.
- WebSub §8 (2026 update) added XSS mitigations for its callback surfaces — general reminder that feed *transport* channels are also content sources.

**[R]** Sanitize feed HTML on ingest or at render with an allowlist (drop script/iframe/object/embed/form; whitelist benign attributes; rewrite relative URLs per §4.6). OWASP XSS Prevention Cheat Sheet is the appropriate practice reference (not fetched this session **[U]**). A privacy-respecting reader implies gating remote image loads (feed images reveal reader IP/timestamps to publishers) — quiet, deterministic setting, not engagement logic.

### 4.8 Truncation, link-only posts, word count / read time

Facts:

- RSS: `description` "can be the full content, a summary or some other form of excerpt at the publisher's discretion" (Profile §5.2.1); nothing tells a reader which one it is.
- Atom: entry may have summary only, content only, or `content src="…"` (out-of-line; MAY be ignored by processors).
- JF: linkblog pattern (`url` + `external_url`) with possibly no meaningful body text; `summary` optional.
- No format carries word count, reading time, or completeness markers. (Media RSS/enclosures say nothing about article completeness.)

**[R]** Word count / estimated read time must be *derived* from sanitized text (strip tags → count words → divide by a words-per-minute constant). This is a product derivation, not a standard. WPM evidence (Brysbaert 2019 meta-analysis, 190 studies/18,573 participants): 238 wpm for adult silent English non-fiction and 260 wpm for fiction (most adults 175–300 / 200–320; lower for children, older adults, second-language readers, varying by language and word length), recorded in [Reading state and external content](../../../experience/research/reading-state-and-external-content.md) §3. Derived read-time from truncated feeds will systematically undercount; display design should avoid implying completeness and never derive an estimate for external-only/stub content. Content availability is tri-state in practice: full content / summary-only / link-only — model it explicitly rather than inferring; the reading-state report proposes the fuller content-class and candidate-link model for OQ-42.

---

## 5. Fetching, caching, and HTTP semantics

### 5.1 Conditional requests (RFC 9110, fetched)

Facts:

- §8.8 Validator Fields: validators are used "within a precondition (§13.1) to make a conditional request"; "An entity tag can be more reliable for validation than a modification date" (§8.8.3).
- §8.8.2 Last-Modified: origin servers SHOULD send it "since its use in conditional requests and evaluating cache freshness can substantially reduce unnecessary transfers".
- §8.8.3 ETag: opaque quoted string, optionally weak (`W/`).
- §13.1.2 If-None-Match: "A recipient MUST use the weak comparison function"; "primarily used in conditional GET requests to enable efficient updates of cached information".
- §13.1.3 If-Modified-Since: "A recipient MUST ignore If-Modified-Since if the request contains an If-None-Match header field" (INM takes precedence).
- §15.4.5 304: server need not transfer the representation; "redirecting the client to make use of that stored representation". 304 must still carry caching headers (ETag, etc.) that a 200 would have.
- §10.2.3 Retry-After: with 503 = expected unavailability; "with any 3xx response… minimum time… before issuing the redirected request"; value is HTTP-date or delay-seconds.
- §12.5.3/§8.4: `Accept-Encoding` negotiation and `Content-Encoding` (e.g., `gzip`) are plain HTTP; compression is transport-level, orthogonal to the feed format.
- JSON Feed 1.1 normative-ish guidance: "Feed readers are strongly advised to use Conditional GET"; publishers "should support Conditional GET".

**[R]** Per-feed fetch state to persist: `url`, `final_url` (after redirects), `etag` (store verbatim, including `W/`), `last_modified`, `last_fetch_at`, `last_status`. Send `If-None-Match` when an ETag exists, else `If-Modified-Since`; on 304 treat fetch as success-with-no-change; on 200 replace stored validators. `HEAD` is *not* a substitute publishers expect for feeds; GET is the norm.

### 5.2 Redirects and feed moves

Facts:

- RFC 9110 §15.4 lists redirect kinds: availability at a different URI (301/302/307/308), choice (300), method-change (303), and stored-result (304).
- RSS Advisory Board "How to Redirect an RSS Feed" (fetched): two publisher strategies — HTTP 301, or a bespoke XML message `<redirect><newLocation>…</newLocation></redirect>` served at the old URL; "RSS readers should be prepared to honor either method. In case of conflict, we recommend that the XML redirect take precedence."
- WebSub §6.1 documents subscription migration through ordinary HTTP redirects from the old topic URL.

**[R]** Follow redirects on fetch (limit hop count); persist `final_url`; keep the *subscription* keyed to the user's subscribed URL, updating it when a 301/308 chain settles (and honoring RSS `<redirect>` messages). Durable article identity must survive feed-URL changes (identity ties to feed record + native id, not to feed URL — reinforcing §3.7-2).

### 5.3 Caching layers (RFC 9111, RFC 5861; fetched)

Facts:

- §4.2.2 heuristic freshness: caches MAY estimate freshness from `Last-Modified`-style values when no explicit expiry exists.
- §3.3: caches may store incomplete 200s under conditions.
- RFC 5861 defines `stale-while-revalidate` (cache MAY serve stale then revalidate in background) and `stale-if-error` (serve stale on upstream error) — **independent of RFC 9111** (verified: 0 occurrences in 9111 text).
- Publisher-side: RSS Profile §4.1.1.18 on `ttl` — "most aggregators check an RSS feed for updates once an hour"; TTL support is sparse/inconsistent; "aggregators that support this element should treat it as a publisher's suggestion… not a hard rule". `skipHours`/`skipDays`: "An aggregator should not request the feed on the hours identified" (recommendation-level).

Fit with an explicit-refresh design: fetching happens only on explicit reader action (refresh/pull-to-refresh), so: **[R]** no timed polling loop in the app; `ttl`/`skipHours` are irrelevant except as informational metadata; caches between app and publisher (CDNs honoring swr/sie) are fine — they serve the explicit request faster but never originate fetches. If a future backend service fetches server-side, *that* component must also obey no-autonomous-refresh semantics (fetch only to serve an explicit sync), which is stricter than typical aggregator polling practice.

### 5.4 Errors, timeouts, user-agent

Facts:

- Retry-After semantics above; 410 Gone exists in HTTP (§15.5.5, cited via §15 status classes — registry text not extracted this session **[U]**); JSON Feed's `expired:true` is the format-level "this feed is finished" signal.
- §10.1.5 User-Agent: "A user agent SHOULD send a User-Agent header field…" (identification purpose).
- JSON Feed suggestion: web-based readers "add a substring of the form `(n subscribers)`… to the user-agent header" — optional, privacy-relevant (subscription-count leakage; a privacy-respecting reader would not do this).

**[R]** (no RFC prescribes these for feeds): descriptive UA string without subscriber counts; sane connect/read timeouts (tens of seconds); bounded redirect chains; exponential backoff only *within* a single explicit session (e.g., retry a flaky mirror), never as background re-polling; treat repeated 4xx as "feed appears broken" quiet state, 410/archive signals as "feed ended" state. These are engineering conventions, to be validated against the Rust HTTP client's documented behavior at implementation time.

### 5.5 Media type registration status (IANA, verified 2026-12-29)

Facts (fetched pages):

- `application/atom+xml`: registered (RFC 4287; RFC 5023 for AtomPub; registration text fetched — charset param, `.atom` extension, base URI per RFC 3023 §6).
- `application/rss+xml`: **not present** in the IANA media-types registry (de-facto convention only).
- `application/feed+json`: **not present** in the IANA media-types registry, despite JSON Feed 1.1's "should be served using the MIME type `application/feed+json`" and its discovery rule ("apps must prefer `application/feed+json`, but should fall back to accepting `application/json`").
- Content sniffing therefore matters in practice: identify RSS/Atom/JF by root element/structure, not solely by `Content-Type`. **[U]** No fetched spec mandates sniffing; it is documented de-facto reader behavior (Feed Validator guidance not fetched).

---

## 6. Discovery, subscriptions, OPML, WebSub

### 6.1 HTML autodiscovery

Facts:

- RSS Advisory Board "RSS Autodiscovery" v1.0 (fetched): `<link rel="alternate" type="application/rss+xml" title="RSS" href="…">` inside `<head>`; "each must identify a different feed"; "publishers should include only one autodiscovery link per page"; first link = main feed; publishers offering multiple formats "should not use autodiscovery links for all of them."
- JSON Feed 1.1 Discovery: `<link rel="alternate" type="application/feed+json" href="…">` — "the same as the feed discovery mechanism used for RSS and Atom"; plus pragmatic `feed.json` path probing suggestion.
- Atom has no in-spec HTML autodiscovery; the same `rel="alternate"` + `application/atom+xml` pattern is the established convention **[U]** (consistent with RSS Board doc framing, not normative in RFC 4287).

### 6.2 Well-known URIs

Facts (RFC 8615 fetched; IANA registry fetched):

- RFC 8615 defines the `/.well-known/` mechanism and IANA registry ("Well-Known URIs").
- The registry (full suffix list extracted 2026-12-29) contains **no feed-discovery suffix** (no "feed" anywhere). So "well-known feed discovery" is not a standard today; discovery is `<link>`-based, plus WebSub headers.
- Nearby facts from the same registry: `host-meta` (WebSub's host-meta discovery was dropped as at-risk), `nodeinfo`, `webfinger` etc. exist — useful context if a future backend wants its own discovery endpoint, but that would be application-namespace, not feed-standard.

### 6.3 WebSub (W3C Recommendation, fetched — 2 June 2026 version)

Facts:

- Roles: publisher / hub / subscriber; topic = the feed URL; "Publishers MUST advertise topic and hub URLs"; discovery order for subscribers: (1) HTTP `Link` headers with `rel="hub"` and exactly one `rel="self"`; (2) embedded `<link>` elements for XML feeds or HTML pages (head placement recommended).
- Subscription: POST `hub.mode=subscribe`, `hub.topic` (must be the *self* URL), `hub.callback`, optional `hub.lease_seconds`, `hub.secret` (HMAC `X-Hub-Signature`, sha1/sha256/sha384/sha512; SHA-256 minimum advised given SHA-1 compromise).
- Distribution: hub POSTs the **full contents** of the topic URL to the callback ("MUST contain the full contents"; for Atom/RSS the hub MAY strip already-delivered entries); subscriber answers 2xx; 410 = delete subscription.
- "Earlier versions of this protocol were called PubSubHubbub." JSON Feed `hubs[].type` explicitly names "WebSub".

Fit: WebSub *pushes* updates — inherently at odds with "no automatic content refresh… no fetching… in the background" unless a backend owns the subscription and only surfaces changes on the reader's explicit sync. **[R]** Future consideration for backends that run as services; never in the client-only app. Ambiguity to revisit: hub payload is the full feed, so a receiving backend would still dedupe by native ids.

### 6.4 RFC 5005 paging/archiving (fetched)

Facts: "paged" feeds are explicitly lossy: "clients SHOULD NOT present paged feeds as coherent or complete"; "archived" feeds (subscription doc + immutable archive docs, `prev-archive`/`next-archive`/`current`) "can be combined to accurately reconstruct the entries"; "complete" feeds contain everything. Relevant when a backend ingests large history (archive crawl is deterministic, not attention automation).

### 6.5 OPML 2.0

Facts (verified this session):

- Canonical URL: http://opml.org/spec2 (live site is JS-rendered — fetched HTML carries the menu/spec title but not the normative body; archived static copies unavailable under rate limit) **[U]**.
- Official example `subscriptionList.opml` (fetched from opml.org): `<opml version="2.0">` → `head` (`title`, `dateCreated`/`dateModified` (RFC 822), `ownerName`, `ownerEmail`, `expansionState`, window state) → `body` → flat or nested `<outline>` elements. Feed outlines carry: `text`, `title`, `description`, `htmlUrl` (site), `xmlUrl` (feed URL), `type="rss"`, `version="RSS2"|"RSS"`, `language`.
- Nesting of outlines = folders (the example is flat; folder nesting is the established convention **[U]** from the spec's outline-tree model).
- Widely-used reader extensions to the attribute set (e.g., folder/category attributes, per-outline flags) are conventions, not OPML-normative **[U]**.

**[R]** Import: parse tolerant (OPML 1.0 files, `type` absent or non-`rss` outlines with `xmlUrl` present), preserve folder tree, dedupe by feed URL. Export: version="2.0", include `text`+`title`, `xmlUrl`, `htmlUrl`, `type="rss"`, `version`, and folders as nested outlines. Treat `xmlUrl` string-equality (after trim) as the feed-merge key.

---

## 7. Implications for the canonical article/feed model and backend contract

Everything in this section is **[R]** (engineering synthesis of the facts above), aligned with calm reader rules: explicit refresh only; durable, per-user, sync-aware state; dismissed/read/starred/progress independent.

### 7.1 Canonical feed record

- `feed_id` (CalmColumn-assigned, stable), `subscribed_url` (user-entered; the OPML `xmlUrl`), `final_url` (post-redirect), `publisher_self_url` (from `atom:link rel="self"` / `feed_url` when present), publisher `feed atom:id` (Atom; stable across publisher-side moves — the most durable feed identity when present), display metadata (title, description, site URL, icon), format tag, validators (`etag`, `last_modified`), fetch bookkeeping (`last_fetch_at`, `last_status`, `last_error`).
- Feed identity for user-facing state = the CalmColumn `feed_id`; all URL/`self`/`id` columns are reconciled metadata. A moved feed (301 chain or RSS `<redirect>`) updates metadata, never creates a new feed record, and never orphans article state.

### 7.2 Canonical article record

- Identity: `article_id` (CalmColumn-assigned), `feed_id`, `native_id` (verbatim string; nullable only for guid-less RSS → weak hash per §3.7-3), `native_id_is_weak` flag, `permalink` (resolved absolute), plus optional syndication provenance (`source_feed_url` / `atom:source` metadata).
- Content: `title_text`, `summary_text` (plain), `content_html` / `content_text` (nullable, mutually derived from source type), `content_completeness` ∈ {full, summary_only, link_only, unknown}, `language`, `authors[]`, `published_at`, `updated_at`, `categories_raw[]`, `attachments[]`, `preview_image`.
- Derivations (computed, not stored as truth): word count / read-time estimate from `content_text`-equivalent sanitized text (WPM evidence in §4.8; never derived from missing/external-only content), sanitized render-ready HTML.
- Reader state lives in separate per-user tables keyed by `article_id` (dismissed / read-state / position / starred / read-later), so re-parsing content on refresh can never touch state — mechanical enforcement of state independence.

### 7.3 Backend adapters (local raw feeds vs server APIs)

- Ingest boundary: adapters parse RSS/Atom/JF (+ media/dc/content namespaces) into the canonical model. Parsing differences stop at the adapter; the domain model and storage are format-agnostic.
- For **local-fetching backends** (the app fetches raw feeds): the adapter owns identity per §3.7 (native id verbatim + feed record) and fetch state per §5.1.
- For **server-API backends** (server assigns item ids, e.g. FreshRSS-style APIs): the server's item id becomes the primary native id for that backend, and *any* exposed publisher guid/link should still be captured when available for cross-backend migration and dedupe. Contract rule: an article's identity within one backend is (backend feed id, backend item id); migrations between backends map through permalink/native-guid when the exporting side exposes them — and accept lossy migration (state carries over per-article where matchable; unmatched items keep state keyed to the new backend's ids). **[U]** Exact FreshRSS API id semantics were not verified in this session; verify against the FreshRSS API docs before contract work.
- Sync-awareness: refreshed content updates content columns; new native ids insert; vanished ids are *not* deleted eagerly (feeds are rolling windows — RFC 5005 paged-feed lossiness is the norm); retention/expiry is a separate explicit policy.

### 7.4 Fetch pipeline sketch (explicit refresh only)

1. GET `final_url||subscribed_url` with stored validators, descriptive UA, `Accept-Encoding: gzip`; bounded redirects; RSS `<redirect>`/301 updates feed URLs.
2. 304 → done, touch `last_fetch_at`. 200 → sniff format by structure (registered-type table §5.5), parse, normalize per §4, upsert by identity, update validators. 3xx-after-limit / 4xx / 5xx → quiet per-feed status; honor `Retry-After` only within the same interactive session.
3. Never schedule fetches from anything but the reader's explicit action.

---

## 8. Open questions

- **OQ-A (identity fallback):** exact weak-id recipe for guid-less RSS items (hash inputs: normalized link? title+date? both, with precedence?) and whether weak-identity rows may later merge into a strong id. Recommended: link-hash first, title+date fallback, merge allowed weak→strong only.
- **OQ-B (cross-feed duplicates):** whether identical permalinks appearing in two subscribed feeds display as one card (which feed wins for state) or as separate articles. Recommendation: separate articles (state isolation), optional quiet duplicate marker; avoids RFC 4287 §8.4-style spoof merges.
- **OQ-C (updated-content policy):** when `updated_at`/content changes after the reader started, refresh stored content silently (restore-as-you-left applies to position/state, not to freezing old text) vs. snapshot-at-first-read. Recommendation: live content + quiet "edited" indicator only if `updated_at` advanced.
- **OQ-D (read-time WPM constant + truncation disclosure):** WPM evidence is cited in §4.8 and [Reading state and external content](../../../experience/research/reading-state-and-external-content.md) §3 (Brysbaert 2019: 238 wpm non-fiction / 260 fiction); truncation/excerpt disclosure and whether/when estimates are shown remain design/validation work under OQ-42.
- **OQ-E (remote images / privacy):** default-gate remote images (privacy promise) vs. render inline; and whether gating is global or per-feed.
- **OQ-F (item retention):** how long articles stay listed after dropping out of the feed window (feeds don't signal deletion); interacts with Later/Favourites/Dismissed longevity.
- **OQ-G (WebSub timing):** defer future evaluation; only meaningful for service-style backends.
- **OQ-H (OPML edge semantics):** folder preservation guarantees and non-`type="rss"` outlines; full normative OPML text should be verified from an archival copy before shipping import/export.

---

## 9. Sources (all fetched 2026-12-29)

Primary specs:

- RSS 2.0 specification (2.0.11) — https://www.rssboard.org/rss-specification
- RSS Best Practices Profile 1.0 — https://www.rssboard.org/rss-profile
- RSS Autodiscovery 1.0 — https://www.rssboard.org/rss-autodiscovery
- How to Redirect an RSS Feed — https://www.rssboard.org/redirect-rss-feed
- Media RSS 1.5.1 — https://www.rssboard.org/media-rss
- Atom Syndication Format, RFC 4287 — https://www.rfc-editor.org/rfc/rfc4287
- Feed Paging and Archiving, RFC 5005 — https://www.rfc-editor.org/rfc/rfc5005
- JSON Feed 1.1 — https://jsonfeed.org/version/1.1 ; Mapping RSS/Atom → JSON Feed — https://jsonfeed.org/mappingrssandatom
- OPML 2.0 — http://opml.org/spec2 (canonical; JS-rendered) + official example https://opml.org/examples/subscriptionList.opml (fetched)
- Content module — http://purl.org/rss/1.0/modules/content/ (via web.resource.org mirror, fetched)
- Dublin Core module — http://purl.org/rss/1.0/modules/dc/ (fetched)
- WebSub, W3C Recommendation (2 June 2026) — https://www.w3.org/TR/websub/
- HTTP semantics, RFC 9110 — https://www.rfc-editor.org/rfc/rfc9110
- HTTP caching, RFC 9111 — https://www.rfc-editor.org/rfc/rfc9111
- Cache-Control extensions (stale-while-revalidate/stale-if-error), RFC 5861 — https://www.rfc-editor.org/rfc/rfc5861
- Well-Known URIs, RFC 8615 — https://www.rfc-editor.org/rfc/rfc8615 ; IANA Well-Known URIs registry — https://www.iana.org/assignments/well-known-uris/well-known-uris.xhtml
- XML Base (2nd ed.), W3C Recommendation — https://www.w3.org/TR/xmlbase/
- IANA media types registry (application/atom+xml registration + full list) — https://www.iana.org/assignments/media-types/media-types.xhtml

Referenced but not fetched this session (verify before relying): WHATWG HTML `link` types (autodiscovery underpinnings), OWASP XSS Prevention Cheat Sheet, RFC 3986 (URI syntax, cited via XML Base/RFC 4287), RFC 4151 (tag URI), RFC 3023 (XML media types), FreshRSS/GReader API item-id semantics, canonical web archiving snapshots of the OPML 2.0 normative text.
