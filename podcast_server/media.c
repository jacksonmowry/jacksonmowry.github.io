#include <arpa/inet.h>
#include <assert.h>
#include <errno.h>
#include <fcntl.h>
#include <netinet/in.h>
#include <signal.h>
#include <stdbool.h>
#include <stdcountof.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/sendfile.h>
#include <sys/socket.h>
#include <sys/un.h>
#include <unistd.h>

int sock = -1;
int port = 8082;

void cleanup(int sig) {
    if (sock >= 0) {
        shutdown(sock, SHUT_RDWR);
        close(sock);
    }
}

typedef struct Media {
    int id;
    const char* title;
    const char* description;
    const char* path;
    int byte_length;
    const char* mime_type;
    const char* guid;
    const char* publish_date;
    int length_seconds;
} Media;

Media media[]    = {(Media){
    .id             = 0,
    .title          = "test title",
    .description    = "test description",
    .path           = "/home/jackson/Downloads/violin_3.wav",
    .byte_length    = 1775254,
    .mime_type      = "audio/wav",
    .guid           = "02f4e29f-8222-4ef9-92f4-1a5e4026704f",
    .publish_date   = "Thu, 23 Jul 2026 17:41:40 -0400",
    .length_seconds = 12,
}};
size_t media_len = countof(media);

typedef struct Request {
    const char* method;
    const char* path;
    const char* protocol;
    size_t headers;
    const char* keys[128];
    const char* vals[128];
} Request;

Request parse_request(char* recv_buf) {
    Request req = {0};

    req.method   = strtok(recv_buf, " ");
    req.path     = strtok(NULL, " ");
    req.protocol = strtok(NULL, " \r\n");

    char* ptr = strtok(NULL, "\r\n");
    do {
        char* saveptr;
        char* key = strtok_r(ptr, ":", &saveptr);
        char* val = strtok_r(NULL, " \r\n", &saveptr);

        req.keys[req.headers] = key;
        req.vals[req.headers] = val;
        req.headers++;
        assert(req.headers < 128);
    } while ((ptr = strtok(NULL, "\r\n")));

    return req;
}

typedef struct Response {
    char* protocol;
    char* code;
    char* reason;
    size_t headers;
    char* keys[128];
    char* vals[128];
    char* body;
    bool is_file;
} Response;

typedef struct Route {
    const char* path;
    const char* method;
    void (*handler)(const Request* req, Response* res, char** path_params,
                    size_t path_params_len);
} Route;

void xml_feed_handler(const Request* req, Response* res, char** path_params,
                      size_t path_params_len) {
    assert(!strcmp("/feed.xml", req->path));
    assert(!strcmp("GET", req->method));
    assert(path_params == NULL);
    assert(path_params_len == 0);

    res->protocol           = strdup("HTTP/1.1");
    res->code               = strdup("200");
    res->reason             = strdup("OK");
    res->keys[res->headers] = strdup("Content-Type");
    res->vals[res->headers] = strdup("application/xml");
    res->headers++;
    res->keys[res->headers] = strdup("Connection");
    res->vals[res->headers] = strdup("close");
    res->headers++;

    res->body            = calloc(4096, 4);
    size_t body_capacity = 4096 * 4;

    int pos = snprintf(res->body, body_capacity,
                       "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    pos += snprintf(
        res->body + pos, body_capacity - pos,
        "<rss version=\"2.0\" "
        "xmlns:itunes=\"http://www.itunes.com/dtds/podcast-1.0.dtd\" "
        "xmlns:content=\"http://purl.org/rss/1.0/modules/content/\">\n");
    pos += snprintf(res->body + pos, body_capacity - pos, "<channel>\n");
    pos += snprintf(res->body + pos, body_capacity - pos,
                    "<title>Custom Podcast Feed</title>\n");
    pos += snprintf(res->body + pos, body_capacity - pos,
                    "<link>http://localhost:%d</link>\n", port);
    pos += snprintf(res->body + pos, body_capacity - pos,
                    "<language>en-us</language>\n");
    pos += snprintf(res->body + pos, body_capacity - pos,
                    "<copyright>&#169; 2025 You</copyright>\n");
    pos += snprintf(res->body + pos, body_capacity - pos,
                    "<itunes:author>You</itunes:author>\n");
    pos += snprintf(
        res->body + pos, body_capacity - pos,
        "<description>Custom Podcast Server Implementation</description>\n");
    pos += snprintf(res->body + pos, body_capacity - pos,
                    "<itunes:type>serial</itunes:type>\n");
    pos += snprintf(
        res->body + pos, body_capacity - pos,
        "<itunes:image href=\"http://localhost:%d/favicon.ico\" />\n", port);
    pos += snprintf(res->body + pos, body_capacity - pos,
                    "<itunes:category>custom</itunes:category>\n");
    pos += snprintf(res->body + pos, body_capacity - pos,
                    "<itunes:explicit>false</itunes:explicit>\n");

    for (size_t i = 0; i < media_len; i++) {
        Media* m = &media[i];
        pos += snprintf(res->body + pos, body_capacity - pos, "<item>\n");
        pos += snprintf(res->body + pos, body_capacity - pos,
                        "<itunes:episodeType>full</itunes:episodeType>\n");
        pos += snprintf(res->body + pos, body_capacity - pos,
                        "<itunes:title>%s</itunes:title>\n", m->title);
        pos += snprintf(res->body + pos, body_capacity - pos,
                        "<title>%s</title>\n", m->title);
        pos += snprintf(res->body + pos, body_capacity - pos,
                        "<description><![CDATA[%s]]></description>\n",
                        m->description);
        pos +=
            snprintf(res->body + pos, body_capacity - pos,
                     "<itunes:summary>%s</itunes:summary>\n", m->description);
        pos += snprintf(res->body + pos, body_capacity - pos,
                        "<enclosure length=\"%d\" type=\"%s\" "
                        "url=\"http://localhost:%d/media/%s\"/>\n",
                        m->byte_length, m->mime_type, port, m->guid);
        pos += snprintf(res->body + pos, body_capacity - pos,
                        "<guid>%s</guid>\n", m->guid);
        pos += snprintf(res->body + pos, body_capacity - pos,
                        "<pubDate>%s</pubDate>\n", m->publish_date);
        pos += snprintf(res->body + pos, body_capacity - pos,
                        "<itunes:duration>%d</itunes:duration>\n",
                        m->length_seconds);
        pos += snprintf(res->body + pos, body_capacity - pos,
                        "<itunes:explicit>false</itunes:explicit>\n");
        pos += snprintf(res->body + pos, body_capacity - pos, "</item>\n");
    }

    pos += snprintf(res->body + pos, body_capacity - pos, "</channel>\n");
    pos += snprintf(res->body + pos, body_capacity - pos, "</rss>\n");

    assert((size_t)pos < body_capacity);
    res->body[pos] = '\0';

    res->keys[res->headers] = strdup("Content-Length");
    res->vals[res->headers] = malloc(16);
    sprintf(res->vals[res->headers], "%zu", strlen(res->body));
    res->headers++;
}

void media_handler(const Request* req, Response* res, char** path_params,
                   size_t path_params_len) {
    assert(!strncmp("/media/", req->path, strlen("/media/")));
    assert(!strcmp("GET", req->method));
    assert(path_params);
    assert(path_params_len == 1);

    // find the media being requested
    Media* m = NULL;
    for (size_t i = 0; i < media_len; i++) {
        if (!strcmp(media[i].guid, path_params[0])) {
            m = media + i;
            break;
        }
    }

    res->protocol = strdup("HTTP/1.1");
    if (!m) {
        res->code               = strdup("404");
        res->reason             = strdup("Not Found");
        res->keys[res->headers] = strdup("Connection");
        res->vals[res->headers] = strdup("close");
        res->headers++;
    } else {
        res->code               = strdup("200");
        res->reason             = strdup("OK");
        res->keys[res->headers] = strdup("Content-Type");
        res->vals[res->headers] = strdup(m->mime_type);
        res->headers++;
        res->keys[res->headers] = strdup("Content-Disposition");
        int len = snprintf(NULL, 0, "inline; filename=\"%s\"", m->title);
        res->vals[res->headers] = malloc(len + 1);
        sprintf(res->vals[res->headers], "inline; filename=\"%s\"", m->title);
        res->headers++;
        res->keys[res->headers] = strdup("filename");
        res->vals[res->headers] = strdup(m->title);
        res->headers++;
        res->keys[res->headers] = strdup("Connection");
        res->vals[res->headers] = strdup("close");
        res->headers++;

        res->body    = strdup(m->path);
        res->is_file = true;
    }
}

void favicon_handler(const Request* req, Response* res, char** path_params,
                     size_t path_params_len) {
    assert(!strcmp("/favicon.ico", req->path));
    assert(!strcmp("GET", req->method));
    assert(path_params == NULL);
    assert(path_params_len == 0);

    res->protocol           = strdup("HTTP/1.1");
    res->code               = strdup("200");
    res->reason             = strdup("OK");
    res->keys[res->headers] = strdup("Content-Type");
    res->vals[res->headers] = strdup("image/png");
    res->headers++;
    res->keys[res->headers] = strdup("Connection");
    res->vals[res->headers] = strdup("close");
    res->headers++;

    res->body    = strdup("icon.png");
    res->is_file = true;
}

Route routes[] = {
    (Route){
        .path    = "/feed.xml",
        .method  = "GET",
        .handler = xml_feed_handler,
    },
    (Route){
        .path    = "/media/{id}",
        .method  = "GET",
        .handler = media_handler,
    },
    (Route){
        .path    = "/favicon.ico",
        .method  = "GET",
        .handler = favicon_handler,
    },
};
size_t routes_len = countof(routes);

bool match_route(const Route* route, const Request* req) {
    // First check if the method matches
    if (strcmp(route->method, req->method)) {
        return false;
    }

    // Then match char by char in route and req paths
    // If we find a {} path parameter walk over it and find the char following
    // to resume matching
    size_t route_idx = 0;
    size_t req_idx   = 0;
    size_t route_len = strlen(route->path);
    size_t req_len   = strlen(req->path);

    char after_path_param;

    while (route_idx < route_len && req_idx < req_len) {
        if (route->path[route_idx] == '{') {
            // Start of path parameter, find } and next char
            // Route: /media/{id}\0
            // Req:   /media/43178043\0
            // Need to find the \0 in both strings to have a match
            while (route_idx < route_len && route->path[route_idx] != '}') {
                route_idx++;
            }
            assert(route->path[route_idx] == '}');

            // 2 possible cases, either we walked off the end, or we're sitting
            // on a }
            if (route_idx + 1 <= route_len && route->path[route_idx] == '}') {
                route_idx++;
                after_path_param = route->path[route_idx];
            } else {
                // Likely the route string is malformed
                return false;
            }

            // Now walk the req path forward until we find `after_path_param`
            while (req_idx < req_len &&
                   req->path[req_idx] != after_path_param) {
                req_idx++;
            }

            // Again, 2 possible cases, either we're past the end or we're on
            // the correct char
            if (req_idx <= req_len && req->path[req_idx] == after_path_param) {
                // Valid match, we're on the same char as the path no, so no
                // need to advance
            } else {
                return false;
            }
        } else {
            if (route->path[route_idx] == req->path[req_idx]) {
                route_idx++;
                req_idx++;
            } else {
                return false;
            }
        }
    }

    // If both idxs are at the end and we haven't returned then we match
    return route_idx == route_len && req_idx == req_len;
}

void parse_path_params(const Route* route, const Request* req,
                       char*** path_params, size_t* num_path_params) {
    // This looks very similar to the route matching code
    size_t route_idx = 0;
    size_t req_idx   = 0;
    size_t route_len = strlen(route->path);
    size_t req_len   = strlen(req->path);

    char after_path_param;

    while (route_idx < route_len && req_idx < req_len) {
        if (route->path[route_idx] == '{') {
            // Start of path parameter, find } and next char
            // Route: /media/{id}\0
            // Req:   /media/43178043\0
            // Need to find the \0 in both strings to have a match
            while (route_idx < route_len && route->path[route_idx] != '}') {
                route_idx++;
            }

            route_idx++;
            after_path_param = route->path[route_idx];

            size_t start_of_path_param = req_idx;
            // Now walk the req path forward until we find `after_path_param`
            while (req_idx < req_len &&
                   req->path[req_idx] != after_path_param) {
                req_idx++;
            }

            size_t end_of_path_param = req_idx;

            // Now we know how long the path parameter is
            *num_path_params = *num_path_params + 1;
            *path_params =
                realloc(*path_params, sizeof(char*) * *num_path_params);

            (*path_params)[(*num_path_params) - 1] =
                malloc((end_of_path_param - start_of_path_param) + 1);
            memcpy((*path_params)[(*num_path_params) - 1],
                   req->path + start_of_path_param,
                   end_of_path_param - start_of_path_param);
            (*path_params)[(*num_path_params) - 1]
                          [end_of_path_param - start_of_path_param] = '\0';
        } else {
            route_idx++;
            req_idx++;
        }
    }
}

int main(int argc, char* argv[]) {
    signal(SIGINT, cleanup);

    sock = socket(AF_INET, SOCK_STREAM, 0);

    if (sock < 0) {
        perror("socket");
        return 1;
    }

    struct sockaddr_in sin = (struct sockaddr_in){
        .sin_family      = AF_INET,
        .sin_port        = htons(port),
        .sin_addr.s_addr = INADDR_ANY,
    };

    for (size_t i = 0; i < 32; i++) {
        sin.sin_port = htons(port + i);

        if (bind(sock, (const struct sockaddr*)&sin, sizeof(sin)) < 0) {
            if (errno == 98) {
                // Port in use, try another one
                continue;
            }

            perror("bind");
            return 1;
        } else {
            port = port + i;
            break;
        }
    }

    printf("Listening on http://127.0.0.1:%d\n", ntohs(sin.sin_port));

    listen(sock, 15);
    struct sockaddr_in cli_in;
    socklen_t cli_len = sizeof(cli_in);
    int clisock;

    char* recv_buffer = malloc(4096);
    size_t recv_len   = 4096;

    while (1) {
        clisock = accept(sock, (struct sockaddr*)&cli_in, &cli_len);
        if (clisock < 0) {
            perror("accept");
            return 1;
        }

        ssize_t bytes_recv = recv(clisock, recv_buffer, recv_len, 0);
        if (bytes_recv == 0) {
            puts("Client connection closed early");
        } else if (bytes_recv == -1) {
            puts("Client connection error");
        }
        recv_buffer[bytes_recv] = '\0';

        Request req = parse_request(recv_buffer);
        for (size_t route = 0; route < routes_len; route++) {
            bool match = match_route(&routes[route], &req);

            if (match) {
                // Now we can parse out any path params
                char** path_params     = NULL;
                size_t num_path_params = 0;

                parse_path_params(&routes[route], &req, &path_params,
                                  &num_path_params);

                Response res = {0};
                routes[route].handler(&req, &res, path_params, num_path_params);

                send(clisock, res.protocol, strlen(res.protocol), 0);
                send(clisock, " ", strlen(" "), 0);
                send(clisock, res.code, strlen(res.code), 0);
                send(clisock, " ", strlen(" "), 0);
                send(clisock, res.reason, strlen(res.reason), 0);
                send(clisock, "\r\n", strlen("\r\n"), 0);
                for (size_t i = 0; i < res.headers; i++) {
                    send(clisock, res.keys[i], strlen(res.keys[i]), 0);
                    send(clisock, ": ", strlen(": "), 0);
                    send(clisock, res.vals[i], strlen(res.vals[i]), 0);
                    send(clisock, "\r\n", strlen("\r\n"), 0);
                }

                if (res.is_file) {
                    int fd = open(res.body, O_RDONLY);
                    if (fd < 0) {
                        perror(res.body);
                        exit(1);
                    }

                    size_t fsize = lseek(fd, 0, SEEK_END);
                    lseek(fd, 0, SEEK_SET);

                    res.keys[res.headers] = strdup("Content-Length");
                    int len               = snprintf(NULL, 0, "%zu", fsize);
                    res.vals[res.headers] = malloc(len + 1);
                    sprintf(res.vals[res.headers], "%zu", fsize);
                    res.headers++;

                    send(clisock, res.keys[res.headers - 1],
                         strlen(res.keys[res.headers - 1]), 0);
                    send(clisock, ": ", strlen(": "), 0);
                    send(clisock, res.vals[res.headers - 1],
                         strlen(res.vals[res.headers - 1]), 0);
                    send(clisock, "\r\n", strlen("\r\n"), 0);
                    send(clisock, "\r\n", strlen("\r\n"), 0);

                    sendfile(clisock, fd, NULL, fsize);
                } else {
                    send(clisock, "\r\n", strlen("\r\n"), 0);

                    if (res.body) {
                        send(clisock, res.body, strlen(res.body), 0);
                    }
                }

                // Close off body
                send(clisock, "\r\n", strlen("\r\n"), 0);
                send(clisock, "\r\n", strlen("\r\n"), 0);

                free(res.protocol);
                free(res.code);
                free(res.reason);
                for (size_t i = 0; i < res.headers; i++) {
                    free(res.keys[i]);
                    free(res.vals[i]);
                }
                free(res.body);

                for (size_t i = 0; i < num_path_params; i++) {
                    free(path_params[i]);
                }
                free(path_params);

                break;
            }
        }

        if (shutdown(clisock, SHUT_RDWR) < 0) {
            perror("shutdown");
        }
        close(clisock);
    }

    free(recv_buffer);
    shutdown(sock, SHUT_RDWR);
    close(sock);

    return 0;
}
