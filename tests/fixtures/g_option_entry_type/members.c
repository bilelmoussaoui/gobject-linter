#include <glib.h>

/* GLib-style: typedef to a named struct defined separately */
typedef struct _Named Named;
struct _Named {
    bool named_bad;
    gboolean named_good;
};

typedef struct {
    gboolean good_none;
    bool bad_none;
    int good_int;
    char *good_str;
} Ctx;

struct Plain {
    bool plain_bad_none;
    gboolean plain_good_none;
};

static Ctx ctx;
static struct Plain plain;

static void
field_access (void)
{
    GOptionEntry dot_entries[] = {
        { "good", 'g', 0, G_OPTION_ARG_NONE, &ctx.good_none, NULL, NULL },
        { "bad", 'b', 0, G_OPTION_ARG_NONE, &ctx.bad_none, NULL, NULL },
        { "plain-good", 'G', 0, G_OPTION_ARG_NONE, &plain.plain_good_none, NULL, NULL },
        { "plain-bad", 'B', 0, G_OPTION_ARG_NONE, &plain.plain_bad_none, NULL, NULL },
        { NULL }
    };
}

static void
arrow_access (void)
{
    Ctx *ctxp = &ctx;
    GOptionEntry arrow_entries[] = {
        { "a-good", 'a', 0, G_OPTION_ARG_NONE, &ctxp->good_none, NULL, NULL },
        { "a-bad", 'A', 0, G_OPTION_ARG_NONE, &ctxp->bad_none, NULL, NULL },
        { NULL }
    };
}

static void
subscript (void)
{
    static gboolean arr_none[4];
    static int arr_int[4];
    static bool arr_str[4];
    /* names[0] is a char *, so &names[0] points at a valid gchar * slot */
    static char *names[4];
    GOptionEntry sub_entries[] = {
        { "s-good", 's', 0, G_OPTION_ARG_NONE, &arr_none[0], NULL, NULL },
        { "s-int", 'i', 0, G_OPTION_ARG_INT, &arr_int[1], NULL, NULL },
        { "s-bad", 'S', 0, G_OPTION_ARG_STRING, &arr_str[2], NULL, NULL },
        { "s-ptr-arr", 'p', 0, G_OPTION_ARG_STRING, &names[0], NULL, NULL },
        { "s-ptr-arr-bad", 'P', 0, G_OPTION_ARG_STRING_ARRAY, &names[1], NULL, NULL },
        { NULL }
    };
}

static void
parameter_access (Named *n)
{
    GOptionEntry param_entries[] = {
        { "p-good", 'P', 0, G_OPTION_ARG_NONE, &n->named_good, NULL, NULL },
        { "p-bad", 'q', 0, G_OPTION_ARG_NONE, &n->named_bad, NULL, NULL },
        { NULL }
    };
}

static void
nested (void)
{
    static Named named[2];
    GOptionEntry nested_entries[] = {
        { "n-good", 'n', 0, G_OPTION_ARG_NONE, &named[0].named_good, NULL, NULL },
        { "n-bad", 'N', 0, G_OPTION_ARG_NONE, &named[1].named_bad, NULL, NULL },
        { NULL }
    };
}

static void
unknown_base (void)
{
    GOptionEntry unknown_entries[] = {
        { "u-arrow", 'u', 0, G_OPTION_ARG_NONE, &unknown->whatever, NULL, NULL },
        { "u-arr", 'U', 0, G_OPTION_ARG_NONE, &unknown_arr[0], NULL, NULL },
        { NULL }
    };
}

static void
comment_in_init_list (void)
{
    static bool commented_bad;
    GOptionEntry commented_entries[] = {
        /* the comment's asterisks must not confuse the parser */
        { "commented-bad", 'C', 0, G_OPTION_ARG_NONE, &commented_bad, NULL, NULL },
        { NULL }
    };
}
