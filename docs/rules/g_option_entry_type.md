Checks that the variable referenced by a `GOptionEntry`'s `arg_data` field has
the type required by its `G_OPTION_ARG_*` value.

## Why?

`GOptionContext` writes through `arg_data` using the type required by the
argument kind. Passing the address of a variable with a different type leads to
undefined behaviour: for example `G_OPTION_ARG_NONE` writes a `gboolean`
(`int`) through the pointer, so using a `bool` corrupts adjacent stack or heap
memory.

## Expected types

| `G_OPTION_ARG_*`                     | Variable type |
|--------------------------------------|---------------|
| `G_OPTION_ARG_NONE`                  | `gboolean`    |
| `G_OPTION_ARG_INT`                   | `gint`        |
| `G_OPTION_ARG_INT64`                 | `gint64`      |
| `G_OPTION_ARG_DOUBLE`                | `gdouble`     |
| `G_OPTION_ARG_STRING`                | `gchar *`     |
| `G_OPTION_ARG_STRING_ARRAY`          | `gchar **`    |
| `G_OPTION_ARG_FILENAME`              | `gchar *`     |
| `G_OPTION_ARG_FILENAME_ARRAY`        | `gchar **`    |
| `G_OPTION_ARG_CALLBACK`              | not checked   |

For the numeric and string kinds, the C equivalents (`int`, `char *`, …) and
`GStrv` are accepted. `G_OPTION_ARG_INT64` also accepts `long long` and
`long`, the forms `gint64` expands to. `G_OPTION_ARG_NONE` requires `gboolean`
specifically.
Variables declared with auto-cleanup macros (`g_autofree`, `g_autoptr`) are
checked like plain declarations.

## Checked `arg_data` forms

`arg_data` is followed through `&var`, struct member access (`&ctx->opt`,
`&ctx.opt`), and array elements (`&opts[i]`), as long as the referenced
declaration or struct definition is visible in the same file. Anything the
type cannot be determined for (casts, foreign definitions, nested member
chains) is skipped rather than guessed.

## Examples

**Bad**:
```c
static bool wait;

static GOptionEntry entries[] = {
  { "wait", 'W', 0, G_OPTION_ARG_NONE, &wait, "Wait", NULL },
  { NULL }
};
```

**Good**:
```c
static gboolean wait;

static GOptionEntry entries[] = {
  { "wait", 'W', 0, G_OPTION_ARG_NONE, &wait, "Wait", NULL },
  { NULL }
};
```
