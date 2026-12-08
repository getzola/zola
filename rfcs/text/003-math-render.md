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
it makes sense we might want Zola to handle the compilation at compile time (say, as an SVG).
Then the author can be assured the math will render correctly and uniformly
for viewers of the website.

This feature is opt-in because the dollar sign can be used in non-math contexts
too and we wouldn't want to mis-render those.
By enabling this feature, the user is sort of committing to
escaping dollar signs (`\$`) when they are used in non-math contexts.
I don't consider this is a downside for a voluntary feature;
people who write math in Markdown are often used to this anyway.

## Guide-level explanation

Besides the default `"none"`, we support two main options, `"browser"` and `"katex"`.
The option `"browser"` does browser-only rendering:
this is [#2708](https://github.com/getzola/zola/pull/2708):
all we do is turn on `Options::ENABLE_MATH`
and otherwise leave everything else exactly the same.
Responsibility for rendering is then at the template level.

Following [#2791](https://github.com/getzola/zola/pull/2791),
we introduce a new section called `markdown.math` into `zola.toml`.
Math rendering can be enabled and configured in your `config.toml`:

```toml
[markdown.math]
# Enable math rendering - options: "none" (default), "browser", "katex"
engine = "katex"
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

#### [KaTeX](https://katex.org) crate `katex-rs`

KaTeX is an alternative rendering engine providing:

- Traditional LaTeX syntax support
- Wide symbol coverage

Rendered expressions are cached.

I think this still requires adding the `katex.css` file
into the HTML template (but no Javascript), e.g.

```html
<link rel="stylesheet"
      href="https://cdn.jsdelivr.net/npm/katex/dist/katex.min.css"
      crossorigin="anonymous">
```

#### Browser-only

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
For `browser`, that's all that needs to be done.

For `katex`, the suggestion was to use <https://github.com/katex-rs/katex-rs>
in order to do the compilation at compile time,
without having to muck around with a JavaScript interpreter.

The [Prior Art][prior-art] section actually has a lot of fairly complete
examples that already implement all of this and more than that.

## Drawbacks

[drawbacks]: #drawbacks

- One additional dependency `katex-rs`,
- Users who have some posts in math and some not in math
  might have to escape all the dollar signs in the non-math posts
  to use this feature.

## Rationale and alternatives

[rationale-and-alternatives]: #rationale-and-alternatives

An alternative to `katex-rs` is
<https://github.com/tmke8/math-core>.

## Prior art

[prior-art]: #prior-art

- [#2708](https://github.com/getzola/zola/pull/2708) is implementing what I call `browser` above.
- The [Discourse thread](https://zola.discourse.group/t/add-opt-in-tex-math-parsing-for-markdown/2964/4)
  provides an RFC but only for the scope of 2708.
- The much older [#2791](https://github.com/getzola/zola/pull/2791)
  includes `katex` and `typst`.
  See [cestef's proposal](https://github.com/cestef/zola/blob/fe7d68329bc2300bdcd9b91609deec5064dbe2de/docs/content/documentation/content/math.md?plain=1).
- cestef has a [newer rewrite](https://github.com/getzola/zola/compare/next...cestef:zola:feat/math-mathml)
  again for both `katex` and `typst`.

## Unresolved questions

[unresolved-questions]: #unresolved-questions

- Would it be prudent to get the `browser` option out the door quickly first
  before working on the katex version?
  - Also is there a better name than `browser`?
    I thought about `client` too, don't love either.
    Another one is `passthrough`.
- Do we prefer `math-core` or `katex-rs`?
- Should we support some options to allow configuration within KaTeX?
  @ateretin wrote the following:

  > If rendering is supported, I would strongly encourage KaTeX to be the engine
  > of choice, and would even more strongly encourage all of its configuration
  > options to be exposed in some manner, since users may want custom macros,
  > configuration for equation numbering, and other advanced options.

  If I'm reading correctly, that requires `katex-rs` crate,
  and then we decide on a specification of how to write those options
  in `zola.toml` so that the compiler would then pass on to whichever crate we use.
  I'm interested in what that might look like.
- @wakamex was interested in per-page switch:

  > one thing i really need is a per-page opt-in so i can turn it on for the 15
  > pages and avoid escaping every $ on 1300+ pages

  I'm curious if others would want this feature.
  It does add some complexity to the configuration.

## Future possibilities

[future-possibilities]: #future-possibilities

### Typst

There was some enthusiasm for using Typst instead of LaTeX.
This is much bigger in scope, since Typst is a large crate.
Also, Typst and LaTeX are not mutually intelligible,
so switching between the two is not generally possible.

[Typst's HTML conversion is WIP](https://typst.app/docs/reference/html/).
However, even in this state,
there is arguably less of a demand for this feature:
if you are using Typst syntax to create your posts,
you could probably use Typst rather than Zola as the SSG anyway.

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
