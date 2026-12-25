+++
title = "Assets in a directory with a date"
+++

without @: {{ get_url(path="/2026-12-21_dated-assets/notes.txt") }}

with @: {{ get_url(path="@/2026-12-21_dated-assets/notes.txt") }}

from current.assets: {% for asset in current.assets %}{{ get_url(path=asset) }}{% endfor %}

cachebusted: {{ get_url(path="/2026-12-21_dated-assets/notes.txt", cachebust=true) }}
