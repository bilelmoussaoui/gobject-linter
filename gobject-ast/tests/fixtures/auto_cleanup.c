#include <glib.h>

static void
first_in_function (void)
{
    g_autofd int fd = -1;
    g_autofree gpointer p = NULL;
    g_autofree char *s = NULL;
}

static void
later_in_function (void)
{
    int leading = 0;
    g_autofree gchar *name = NULL;
    g_autofree char **argv = NULL;
    g_autofd int fd = -1;
    g_autoptr(GStrv) strv = NULL;
    g_autofree char *a = NULL, *b = NULL;
}
