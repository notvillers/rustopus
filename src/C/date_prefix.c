#include <stddef.h>
#include <time.h>

static void safe_localtime(const time_t *now, struct tm *out) {
#ifdef _WIN32
    localtime_s(out, now);
#else
    localtime_r(now, out);
#endif
}

/* Both functions write into a buffer the caller owns and return how many
   bytes they wrote (0 when it does not fit). A static buffer here would be
   one buffer for the whole process, and the server logs from several worker
   threads at once: one call could overwrite the text another is reading. */

size_t get_datetime_str_c(char *buffer, size_t size) {
    time_t now;
    struct tm t = {0};

    if (buffer == NULL || size == 0) {
        return 0;
    }
    time(&now);
    safe_localtime(&now, &t);
    return strftime(buffer, size, "%Y.%m.%d %H:%M:%S", &t);
}

size_t get_date_str_c(char *buffer, size_t size) {
    time_t now;
    struct tm t = {0};

    if (buffer == NULL || size == 0) {
        return 0;
    }
    time(&now);
    safe_localtime(&now, &t);
    return strftime(buffer, size, "%Y.%m.%d", &t);
}
