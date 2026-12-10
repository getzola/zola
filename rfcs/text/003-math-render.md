- Feature Name: math-render
- Start Date: 2026-11-04
- RFC PR: [zola/rfcs#003](https://github.com/getzola/zola/pulls/3324)

## Summary

[summary]: #summary

Add (opt-in) math support to Zola so that posters that use math
in their Markdown (`$ … $`) are able to do so natively.

## Motivation

[motivation]: #motivation

Currently, Zola does not support math rendering natively.
The workaround currently is to have rendering done by MathJax or KaTeX
on the client side via JavaScript libraries.

This can work alright for light uses of math.
For an example of my own blog,
[this post of mine](https://github.com/vEnhance/wall.evanchen.cc/blob/main/content/000077.md?plain=1)
renders [fine via KaTeX](https://wall.evanchen.cc/77/).

However, there are a couple of disadvantages.

(1) Certain expressions can get mangled due to `pulldown-cmark`,
due to its interpretation of the escaping of backslashes.
Here are two examples.

(1a) The notations `$\{1,2,\dots,n\}$`.
The `pulldown-cmark` would kill the backslashes in front of the curly braces,
resulting in `${1,2,\dots,n}$` instead;
this causes MathJax/KaTeX to not render the curly set braces.

(1b) The $2 \times 2$ matrix

```latex
$$
\begin{matrix}
1 & 0 \\
0 & 1
\end{matrix}
$$
```

would not render correctly,
because the double-backslash gets mangled into a single backslash.
Working around this would require typing a quadruple-backslash right now,
which is an abomination.

(2) This pushes the burden of rendering the math onto the client;
for example, they would need to have JavaScript enabled.
Since Zola is for mostly static sites,
it makes sense we might want Zola to handle the compilation at compile time
(say, via MathML).
Then the author can be assured the math will render correctly and uniformly
for viewers of the website.

This feature is opt-in because the dollar sign can be used in non-math contexts
too and we wouldn't want to mis-render those.
By enabling this feature, the user is sort of committing to
escaping dollar signs (`\$`) when they are used in non-math contexts.
I don't consider this is a downside for a voluntary feature;
people who write math in Markdown are often used to this anyway.

## Guide-level explanation

Besides the default `"none"`, we support two main options,
`"passthrough"` and `"mathml"`.
The option `"passthrough"` does browser-only rendering:
this is [#2708](https://github.com/getzola/zola/pull/2708):
all we do is turn on `Options::ENABLE_MATH`
and otherwise leave everything else exactly the same.
Responsibility for rendering is then at the template level.

Following [#2791](https://github.com/getzola/zola/pull/2791),
we introduce a new section called `markdown.math` into `zola.toml`.
Math rendering can be enabled and configured in your `config.toml`:

```toml
[markdown.math]
# Enable math rendering - options: "none" (default), "passthrough", "mathml"
engine = "mathml"
```

In addition, we allow the option to be overriden per page

```toml
# optional, per page. default: unset, which uses the site's markdown.math.engine
math = "mathml" # or "none", "passthrough"
```

### Writing Math Expressions

For inline math expressions, surround your LaTeX formula with single dollar signs:

```md
Einstein's famous equation: $E = m c^2$
```

For block/display math expressions, use double dollar signs:

```md
$$
lim_(x \to \infty) \frac{1}{x} = 0
$$
```

### Rendering Options

#### MathML

Via [math-core](https://crates.io/crates/math-core) crate, at compile time.

#### Passthrough (browser-only)

Do not do any rendering at compilation time.
All we do is pass in `Options::ENABLE_MATH` to `pulldown-cmark`
so that any math is preserved in
`<span class="math math-inline"></span>`
`<span class="math math-display"></span>`.

Example code for template to do this rendering
(from [#2708](https://github.com/getzola/zola/pull/2708)):

```html
    <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/katex@0.16.11/dist/katex.min.css"
        integrity="sha384-nB0miv6/jRmo5UMMR1wu3Gz6NLsoTkbqJghGIsx//Rlm+ZU03BU6SQNC66uf4l5+"
        crossorigin="anonymous">
    <script defer src="https://cdn.jsdelivr.net/npm/katex@0.16.11/dist/katex.min.js"
        integrity="sha384-7zkQWkzuo3B5mTepMUcHkMB5jZaolc2xDwL6VFqjFALcbeS9Ggm/Yr2r3Dy4lfFg"
        crossorigin="anonymous"></script>
    <script defer>
        document.addEventListener("DOMContentLoaded", function () {
            const macros = {};
            for (let el of document.getElementsByClassName('math')) {
              katex.render(el.textContent, el, {
                output: 'html',
                throwOnError: false,
                displayMode: el.classList.contains('math-display'),
                macros,
              });
            }
        });
    </script>
```

## Reference-level explanation

[reference-level-explanation]: #reference-level-explanation

The first step is to add `Options::ENABLE_MATH`
to make sure the Markdown rendering preserves the math elements as-is.
For `passthrough`, that's all that needs to be done.

For `mathml`, the suggestion was to use <https://crates.io/crates/math-core>
in order to do the compilation at compile time,
without having to muck around with a JavaScript interpreter.

The [Prior Art][prior-art] section actually has a lot of fairly complete
examples that already implement all of this and more than that.

## Drawbacks

[drawbacks]: #drawbacks

- One additional dependency `math-core`.
- Users might have to escape some dollar signs.

## Rationale and alternatives

[rationale-and-alternatives]: #rationale-and-alternatives

An alternative to `math-core` is
<https://github.com/katex-rs/katex-rs>
(this in fact has more daily downloads than math-core).

## Prior art

[prior-art]: #prior-art

- [#2708](https://github.com/getzola/zola/pull/2708) is implementing what I call `passthrough` above.
- The [Discourse thread](https://zola.discourse.group/t/add-opt-in-tex-math-parsing-for-markdown/2964/4)
  provides an RFC but only for the scope of 2708.
- The much older [#2791](https://github.com/getzola/zola/pull/2791)
  includes `katex` and `typst`.
  See [cestef's proposal](https://github.com/cestef/zola/blob/fe7d68329bc2300bdcd9b91609deec5064dbe2de/docs/content/documentation/content/math.md?plain=1).
- cestef has a [newer rewrite](https://github.com/getzola/zola/compare/next...cestef:zola:feat/math-mathml)
  again for both `katex` and `typst`.
- wakamex has a [fork implementing `math-core`](https://github.com/wakamex/zola/commit/04ab32167c947d43aeb2cc31f3a17a00175f6c7b)

## Unresolved questions

[unresolved-questions]: #unresolved-questions

- Would it be prudent to get the `passthrough` option out the door quickly first
  before working on the server-side compiled version?

- Do we have interest in also adding KaTeX as an option?
  This would presumably be with the `katex-rs` crate.

- Should we support some options to allow configuration?
  @aterenin wrote the following:

  > If rendering is supported, I would strongly encourage KaTeX to be the engine
  > of choice, and would even more strongly encourage all of its configuration
  > options to be exposed in some manner, since users may want custom macros,
  > configuration for equation numbering, and other advanced options.

  The [example configuration file from math-core](https://github.com/tmke8/math-core)
  is currently in TOML, so we could consider appending it to `zola.toml`
  and reading those options in.
  (Although it may not [stay that way](https://github.com/tmke8/math-core/issues/772).)
  This would for example allow the use of custom macros
  like `bb = '\mathbb{#1}'`.

## Future possibilities

[future-possibilities]: #future-possibilities

### Typst

There was some enthusiasm for using Typst instead of LaTeX.
This is much bigger in scope, since Typst is a large crate.

[Typst has HTML conversion as WIP](https://typst.app/docs/reference/html/).
However, even in this state,
there is arguably less of a demand for this to be part of Zola:
if you are using Typst syntax to create your posts,
I would say might want to use Typst rather than Zola as the SSG anyway.

Note that Typst and LaTeX syntax are **not mutually compatible**,
because the markup language is completely different.
This means that switching between them is not generally possible
(without changing all the posts from one language to another).
In other words, the choice of `engine` also dictates which language
is used between dollar signs.

### Options to `pulldown-cmark`

Also, one thing that it occurs to me as I was reading through the Discourse
was that there are other cases where some `pulldown-cmark` option
would have been nice but wasn't exposed through Zola,
such as [rendering hard breaks](https://zola.discourse.group/t/from-quartz-to-zola-bypassing-hugo/2969/2).
So I wonder whether maybe there's some way we can just more systematically
allow passing options directly to `pulldown-cmark` in `zola.toml`,
rather than handling these cases one at a time.
