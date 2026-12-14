#include <glib.h>

static gboolean opt_print_caps;
static bool opt_wait;
static int opt_count;
static gint64 opt_limit;
static long long opt_ll;
static long opt_l;
static int opt_wrong_int64;
static double opt_ratio;
static char *opt_name;
static char **opt_names;
static GStrv opt_strv;
static int opt_wrong_string;

static gboolean
my_cb (const gchar *name, const gchar *value, gpointer data, GError **error)
{
    return TRUE;
}

static GOptionEntry entries[] = {
    { "print-caps", 'p', 0, G_OPTION_ARG_NONE, &opt_print_caps, NULL, NULL },
    { "wait", 'w', 0, G_OPTION_ARG_NONE, &opt_wait, NULL, NULL },
    { "count", 'c', 0, G_OPTION_ARG_INT, &opt_count, NULL, NULL },
    { "limit", 'l', 0, G_OPTION_ARG_INT64, &opt_limit, NULL, NULL },
    { "ll", 0, 0, G_OPTION_ARG_INT64, &opt_ll, NULL, NULL },
    { "l", 0, 0, G_OPTION_ARG_INT64, &opt_l, NULL, NULL },
    { "bad-int64", 0, 0, G_OPTION_ARG_INT64, &opt_wrong_int64, NULL, NULL },
    { "ratio", 'r', 0, G_OPTION_ARG_DOUBLE, &opt_ratio, NULL, NULL },
    { "name", 'n', 0, G_OPTION_ARG_STRING, &opt_name, NULL, NULL },
    { "names", 'N', 0, G_OPTION_ARG_STRING_ARRAY, &opt_names, NULL, NULL },
    { "strv", 'S', 0, G_OPTION_ARG_STRING_ARRAY, &opt_strv, NULL, NULL },
    { "bad-string", 'b', 0, G_OPTION_ARG_STRING, &opt_wrong_string, NULL, NULL },
    { "callback", 'C', 0, G_OPTION_ARG_CALLBACK, my_cb, NULL, NULL },
    { NULL }
};

static void
parse_arguments (void)
{
    bool wait = false;
    gboolean verbose = false;
    char *name = NULL;
    int count = 0;
    GOptionEntry local_entries[] = {
        { "wait", 'W', 0, G_OPTION_ARG_NONE, &wait, NULL, NULL },
        { "verbose", 'v', 0, G_OPTION_ARG_NONE, &verbose, NULL, NULL },
        { "name", 'n', 0, G_OPTION_ARG_STRING, &name, NULL, NULL },
        { "count", 'c', 0, G_OPTION_ARG_INT, &count, NULL, NULL },
        { "missing", 'm', 0, G_OPTION_ARG_NONE, &unknown, NULL, NULL },
        { .long_name = "designated", .arg = G_OPTION_ARG_NONE, .arg_data = &wait },
        { NULL }
    };
}

static void
parse_with_cleanup (void)
{
    g_autofree gchar *auto_name = NULL;
    g_autofree char *auto_count = NULL;
    g_autoptr(GStrv) auto_filters = NULL;
    GOptionEntry local_entries[] = {
        { "auto-name", 'a', 0, G_OPTION_ARG_STRING, &auto_name, NULL, NULL },
        { "auto-count", 'c', 0, G_OPTION_ARG_INT, &auto_count, NULL, NULL },
        { "auto-filters", 'f', 0, G_OPTION_ARG_STRING_ARRAY, &auto_filters, NULL, NULL },
        { NULL }
    };
}

static void
parse_mixed (void)
{
    gboolean wait = FALSE;
    bool wrong = TRUE;
    gint64 limit = 0;
    GOptionEntry mixed_entries[] = {
        { .arg = G_OPTION_ARG_NONE, &wait },
        { .flags = 0, G_OPTION_ARG_NONE, &wrong },
        { "mixed", 0, .arg = G_OPTION_ARG_INT64, &limit },
        { .long_name = "full-mixed", 'f', 0, G_OPTION_ARG_NONE, &wrong },
        { .arg = G_OPTION_ARG_NONE, &wrong },
        { NULL }
    };
}
