/* libevent handles HTTP framing and writes replies after the Rust callback returns. */
#include <event2/buffer.h>
#include <event2/event.h>
#include <event2/http.h>
#include <event2/keyvalq_struct.h>
#include <limits.h>
#include <netinet/in.h>
#include <netdb.h>
#include <event2/bufferevent.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#ifdef APP_LOCAL_ASSETS
#include <errno.h>
#include <fcntl.h>
#include <strings.h>
#include <sys/stat.h>
#include <unistd.h>
#endif

typedef void (*handler_fn)(const void *, struct evhttp_request *, const char *, const unsigned char *, size_t);
struct application { const void *context; handler_fn handler; };

static void dispatch(struct evhttp_request *request, void *opaque) {
    struct application *app = opaque;
    const char *method;
    switch (evhttp_request_get_command(request)) {
    case EVHTTP_REQ_GET: method = "GET"; break;
    case EVHTTP_REQ_HEAD: method = "HEAD"; break;
    case EVHTTP_REQ_POST: method = "POST"; break;
    case EVHTTP_REQ_PUT: method = "PUT"; break;
    case EVHTTP_REQ_DELETE: method = "DELETE"; break;
    case EVHTTP_REQ_PATCH: method = "PATCH"; break;
    case EVHTTP_REQ_OPTIONS: method = "OPTIONS"; break;
    case EVHTTP_REQ_TRACE: method = "TRACE"; break;
    default: evhttp_send_error(request, 405, NULL); return;
    }
    const struct evhttp_uri *uri = evhttp_request_get_evhttp_uri(request);
    const char *encoded = uri ? evhttp_uri_get_path(uri) : NULL;
    size_t size = 0;
    char *path = encoded ? evhttp_uridecode(*encoded ? encoded : "/", 0, &size) : NULL;
    if (!path) { evhttp_send_error(request, 400, NULL); return; }
    app->handler(app->context, request, method, (const unsigned char *)path, size);
    free(path);
}
int app_server_host(struct evhttp_request *req, char *out, size_t cap) {
    struct sockaddr_storage addr;
    socklen_t len = sizeof(addr);
    struct evhttp_connection *conn = evhttp_request_get_connection(req);
    if (!conn) return -1;
    evutil_socket_t fd = bufferevent_getfd(evhttp_connection_get_bufferevent(conn));
    char host[NI_MAXHOST], port[NI_MAXSERV];
    if (getsockname(fd, (struct sockaddr *)&addr, &len) ||
        getnameinfo((struct sockaddr *)&addr, len, host, sizeof(host), port, sizeof(port), NI_NUMERICHOST | NI_NUMERICSERV))
        return -1;
    const int ipv6 = addr.ss_family == AF_INET6;
    return snprintf(out, cap, "%s%s%s:%s", ipv6 ? "[" : "", host, ipv6 ? "]" : "", port);
}
const char *app_query(struct evhttp_request *req) {
    const char *query = evhttp_uri_get_query(evhttp_request_get_evhttp_uri(req));
    return query ? query : "";
}
const char *app_content_type(struct evhttp_request *req) {
    const char *value = evhttp_find_header(evhttp_request_get_input_headers(req), "Content-Type");
    return value ? value : "";
}
size_t app_body_size(struct evhttp_request *req) {
    return evbuffer_get_length(evhttp_request_get_input_buffer(req));
}
const unsigned char *app_body_bytes(struct evhttp_request *req) {
    return evbuffer_pullup(evhttp_request_get_input_buffer(req), -1);
}
void app_visit_headers(struct evhttp_request *req, void *context,
                       void (*visit)(void *, const char *, const char *)) {
    const struct evkeyvalq *headers = evhttp_request_get_input_headers(req);
    for (const struct evkeyval *h = headers->tqh_first; h; h = h->next.tqe_next) {
        visit(context, h->key, h->value);
    }
}
int app_add_header(struct evhttp_request *req, const char *key, const char *value) {
    return evhttp_add_header(evhttp_request_get_output_headers(req), key, value);
}
static void send_buffer(struct evhttp_request *req, int status, const char *reason, struct evbuffer *body, int layers) {
#ifdef APP_MIDDLEWARE_HEADERS
    size_t count = evbuffer_get_length(body);
    struct evkeyvalq *headers = evhttp_request_get_output_headers(req);
#include "middleware_headers.inc"
#endif
    evhttp_send_reply(req, status, reason, body);
    evbuffer_free(body);
}
void app_reply(struct evhttp_request *req, int status, const char *reason, const unsigned char *data, size_t count, int layers) {
    struct evbuffer *body = evbuffer_new();
    if (!body || (count && evbuffer_add(body, data, count) != 0)) {
        if (body) evbuffer_free(body);
        evhttp_send_error(req, 500, NULL);
        return;
    }
    send_buffer(req, status, reason, body, layers);
}
void app_internal_error(struct evhttp_request *req) {
    static const unsigned char message[] = "Internal Server Error\n";
    struct evkeyvalq *headers = evhttp_request_get_output_headers(req);
    evhttp_clear_headers(headers);
    evhttp_add_header(headers, "Content-Type", "text/plain; charset=utf-8");
    app_reply(req, 500, NULL, message, sizeof(message) - 1, INT_MAX);
}
#ifdef APP_LOCAL_ASSETS
static const char *asset_type(const char *name) {
    static const struct { const char *extension, *type; } types[] = {
#include "asset_types.inc"
    };
    const char *ext = strrchr(name, '.');
    if (ext) {
        for (size_t i = 0; i < sizeof(types) / sizeof(types[0]); ++i)
            if (strcasecmp(ext, types[i].extension) == 0) return types[i].type;
    }
    return "application/octet-stream";
}

/* Walk relative to open directories so an editor's rename cannot redirect a lookup
   outside the selected root. A nonblocking open also lets us reject special files. */
static int open_asset(int root, char *path) {
    int dir = dup(root);
    while (dir >= 0) {
        char *slash = strchr(path, '/');
        if (slash) *slash = '\0';
        if (!*path || !strcmp(path, ".") || !strcmp(path, "..")) {
            close(dir);
            return -1;
        }
        int fd = openat(dir, path, O_RDONLY | O_NOFOLLOW | O_CLOEXEC | O_NONBLOCK | (slash ? O_DIRECTORY : 0));
        close(dir);
        if (!slash) return fd;
        dir = fd;
        path = slash + 1;
    }
    return -1;
}

void app_local_asset(struct evhttp_request *req, int root, const char *name, int layers) {
    char *path = strdup(name);
    if (!path) { app_internal_error(req); return; }
    int fd = open_asset(root, path);
    free(path);
    struct stat st;
    app_add_header(req, "Cache-Control", "no-store");
    if (fd < 0 || fstat(fd, &st) != 0 || !S_ISREG(st.st_mode)) {
        if (fd >= 0) close(fd);
        app_add_header(req, "Content-Type", "text/plain");
        app_reply(req, 404, NULL, (const unsigned char *)"Not Found", 9, layers);
        return;
    }
    struct evbuffer *body = evbuffer_new();
    int n = -1;
    if (body) {
        do { n = evbuffer_read(body, fd, 65536); } while (n > 0 || (n < 0 && errno == EINTR));
    }
    close(fd);
    if (n < 0) {
        if (body) evbuffer_free(body);
        app_internal_error(req);
        return;
    }
    app_add_header(req, "Content-Type", asset_type(name));
    send_buffer(req, 200, NULL, body, layers);
}
#endif
static void stop_server(evutil_socket_t sig, short events, void *context) {
    (void)sig;
    (void)events;
    event_base_loopexit(context, NULL);
}

int app_listen(const char *host, unsigned short port, const void *context, handler_fn handler) {
    struct application app = {context, handler};
    struct event_base *base = event_base_new();
    if (!base) return 1;
    struct evhttp *http = evhttp_new(base);
    int result = 1;
    struct event *stop = evsignal_new(base, SIGTERM, stop_server, base);
    struct event *interrupt = evsignal_new(base, SIGINT, stop_server, base);
    if (http && stop && interrupt && event_add(stop, NULL) == 0 && event_add(interrupt, NULL) == 0) {
        evhttp_set_default_content_type(http, NULL);
        evhttp_set_allowed_methods(http, EVHTTP_REQ_GET | EVHTTP_REQ_HEAD | EVHTTP_REQ_POST | EVHTTP_REQ_PUT |
                                   EVHTTP_REQ_DELETE | EVHTTP_REQ_PATCH | EVHTTP_REQ_OPTIONS | EVHTTP_REQ_TRACE);
        evhttp_set_max_headers_size(http, 65536);
        evhttp_set_max_body_size(http, 8 * 1024 * 1024);
        evhttp_set_timeout(http, 30);
        evhttp_set_gencb(http, dispatch, &app);
        struct evhttp_bound_socket *bound = evhttp_bind_socket_with_handle(http, host, port);
        if (bound) {
            struct sockaddr_storage addr;
            socklen_t size = sizeof(addr);
            if (getsockname(evhttp_bound_socket_get_fd(bound), (struct sockaddr *)&addr, &size) == 0) {
                unsigned short actual = addr.ss_family == AF_INET6 ? ((struct sockaddr_in6 *)&addr)->sin6_port
                                                                  : ((struct sockaddr_in *)&addr)->sin_port;
                fprintf(stderr, "Listening on %s port %u\n", host, ntohs(actual));
                fflush(stderr);
                result = event_base_dispatch(base) < 0;
            }
        } else { fprintf(stderr, "Cannot bind %s port %u\n", host, port); }
    }
    if (http) evhttp_free(http);
    if (interrupt) event_free(interrupt);
    if (stop) event_free(stop);
    event_base_free(base);
    return result;
}
