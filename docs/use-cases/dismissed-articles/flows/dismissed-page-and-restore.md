# F-09 — Dismissed page & Restore

```mermaid
flowchart TD
    A[Open Dismissed page] --> B{Dismissed cards exist?}
    B -- no --> C[Empty state: Nothing dismissed yet<br/>Explain swipe left]
    B -- yes --> D[Show dismissed cards, newest dismissed first<br/>Show read defaults on]
    D --> E{Reader action}
    E -- Restore button/menu --> F[Restore optimistically]
    E -- swipe left contextual --> F
    F --> G[Card leaves Dismissed with Undo snackbar]
    G --> H[Card returns to Feed if eligible and not deferred;<br/>Later if deferred; Favourites if starred; states preserved]
    E -- Star/Unstar or Read later --> I[Update state, stay on Dismissed]
    D --> J[Open card -> Reader; back returns to Dismissed]
```

1. Dismissed page (Account menu → Dismissed articles): compact top bar Back + title Dismissed, Show read(default on), Account; no Refresh/Feed controls/Add feed; bottom nav origin selected; Back returns previous list preserving scroll/state.
2. Content: dismissed cards newest dismissed first; same card layout; reading state/progress/defer/star visible; no repeated Dismissed label; Show read off hides read.
3. Actions: left swipe contextual Restore (underlay "Restore", snackbar "Restored · Undo"); right swipe Read later/Remove from Later (card stays); overflow Read later/Star/Restore and reading actions by state (unread Mark as read only; in progress Mark as read and Mark as unread; read Mark as unread only); explicit Restore button/menu always; card tap Reader; star toggles.
4. Restore returns per eligibility: Feed next explicit refresh if included/not deferred/Show read/within First X, Later if deferred, Favourites if starred, always Source; states unchanged; Undo after restore re-dismisses.
5. Empty "Nothing dismissed" / "Swipe left on a card you don't want to see again. You can always find it here." / Go to Feed. Loading/error/offline as Feed; no bulk clear.
