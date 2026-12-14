#include <glib.h>

static void
init_list_with_comment (void)
{
    GOptionEntry entries[] = {
        /* wait: G_OPTION_ARG_NONE writes a gboolean */
        { "wait", 'W', 0, G_OPTION_ARG_NONE, NULL, NULL, NULL },
        { NULL }
    };
    GOptionEntry *entries_ptr[] = { entries, NULL };
}

static void
initializer_stars (void)
{
    char *star_string = "*";
    char **split = g_strsplit("*", "*", 0);
    char ch = '*';
    GOptionEntry e = { "*", '*', 0, G_OPTION_ARG_NONE, NULL, "*", "*" };
}
