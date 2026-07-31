#include <arpa/inet.h>
#include <assert.h>
#include <bits/time.h>
#include <fcntl.h>
#include <netinet/in.h>
#include <sqlite3.h>
#include <stdbool.h>
#include <stdcountof.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/fcntl.h>
#include <sys/sendfile.h>
#include <sys/socket.h>
#include <sys/un.h>
#include <time.h>
#include <unistd.h>
#include <uuid/uuid.h>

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
    int downloads;
} Media;

typedef struct ArenaAllocator {
    void* base;
    void* curr;
    void* max;
} ArenaAllocator;

void* arena_alloc(ArenaAllocator* a, size_t size) {
    if (a->curr + size >= a->max) {
        assert(0);
        return NULL;
    }

    void* ret = a->curr;
    a->curr += size;

    return ret;
}

void* arena_realloc(ArenaAllocator* a, void* old, size_t old_size,
                    size_t new_size) {
    if (old_size == new_size) {
        return old;
    }

    if (a->curr + new_size >= a->max) {
        assert(0);
        return NULL;
    }

    void* new = a->curr;
    a->curr += new_size;

    if (old && old_size) {
        memcpy(new, old, old_size);
    }

    return new;
}

void* arena_strdup(ArenaAllocator* a, const char* s) {
    size_t len = strlen(s);
    char* ret  = arena_alloc(a, len + 1);
    strcpy(ret, s);
    ret[len] = '\0';

    return ret;
}

void arena_reset(ArenaAllocator* a) { a->curr = a->base; }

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
    req.protocol = strtok(NULL, " \n");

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
    size_t body_cap;
    size_t body_len;
    char* body;
    bool is_file;
} Response;

typedef struct Route {
    const char* path;
    const char* method;
    void (*handler)(ArenaAllocator*, sqlite3* db, const Request, Response*,
                    char** path_params, size_t path_params_len);
} Route;

bool match_route(ArenaAllocator* a, const Request* req, char*** path_params,
                 size_t* path_params_len, Route* route) {
    char* scratch_buf = arena_alloc(a, 256);

    size_t path_len = strlen(route->path);
    size_t req_idx  = 0;
    bool match      = true;

    for (size_t j = 0; j < path_len; j++) {
        switch (route->path[j]) {
        case '{': {
            // Start of a path parameter
            // Find the end of the path parameter and note the chracter that
            // follows
            char end_c;
            size_t iter = j;

            while (iter < path_len && route->path[iter] != '}') {
                iter++;
            }

            assert(route->path[iter] == '}');
            end_c = route->path[iter + 1];

            // Now parse the path param from the request
            *path_params = arena_realloc(
                a, *path_params, *path_params_len * sizeof(**path_params),
                (*path_params_len + 1) * sizeof(**path_params));

            size_t scratch_idx = 0;
            while (req->path[req_idx] != end_c) {
                scratch_buf[scratch_idx++] = req->path[req_idx++];
            }
            scratch_buf[scratch_idx] = '\0';
            assert(req->path[req_idx] == end_c);

            (*path_params)[*path_params_len] = arena_strdup(a, scratch_buf);
            *path_params_len                 = *path_params_len + 1;

            j += iter;
        } break;
        default: {
            if (route->path[j] == req->path[req_idx]) {
                req_idx++;
            } else {
                return false;
            }
        } break;
        }
    }

    return true;
}

void xml_feed_handler(ArenaAllocator* a, sqlite3* db, const Request req,
                      Response* res, char** path_params,
                      size_t path_params_len) {
    assert(!strcmp("/feed.xml", req.path));
    assert(!strcmp("GET", req.method));

    res->code               = "200";
    res->reason             = "OK";
    res->keys[res->headers] = "Content-Type";
    res->vals[res->headers] = "application/xml";
    res->headers++;

    sqlite3_stmt* select_stmt;
    char* sql_select = "SELECT * FROM media;";
    int rc           = sqlite3_prepare_v2(db, sql_select, strlen(sql_select),
                                          &select_stmt, NULL);
    if (rc != SQLITE_OK) {
        fprintf(stderr, "Failed to prepare (%s), \"%s\"\n", sqlite3_errstr(rc),
                sql_select);
        sqlite3_close(db);
        exit(1);
    }

    int pos = snprintf(res->body, res->body_cap,
                       "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    pos += snprintf(
        res->body + pos, res->body_cap - pos,
        "<rss version=\"2.0\" "
        "xmlns:itunes=\"http://www.itunes.com/dtds/podcast-1.0.dtd\" "
        "xmlns:content=\"http://purl.org/rss/1.0/modules/content/\">\n");
    pos += snprintf(res->body + pos, res->body_cap - pos, "<channel>\n");

    pos += snprintf(res->body + pos, res->body_cap - pos,
                    "<title>Custom Podcast Feed</title>\n");
    pos += snprintf(res->body + pos, res->body_cap - pos,
                    "<link>http://localhost:6900</link>\n");
    pos += snprintf(res->body + pos, res->body_cap - pos,
                    "<language>en-us</language>\n");
    pos += snprintf(res->body + pos, res->body_cap - pos,
                    "<copyright>&#169; 2025 You</copyright>\n");
    pos += snprintf(res->body + pos, res->body_cap - pos,
                    "<itunes:author>You</itunes:author>\n");
    pos += snprintf(
        res->body + pos, res->body_cap - pos,
        "<description>Custom Podcast Server Implementation</description>\n");
    pos += snprintf(res->body + pos, res->body_cap - pos,
                    "<itunes:type>serial</itunes:type>\n");
    pos += snprintf(
        res->body + pos, res->body_cap - pos,
        "<itunes:image href=\"http://localhost:6900/favicon.ico\" />\n");
    pos += snprintf(res->body + pos, res->body_cap - pos,
                    "<itunes:category>custom</itunes:category>\n");
    pos += snprintf(res->body + pos, res->body_cap - pos,
                    "<itunes:explicit>false</itunes:explicit>\n");

    // Emit <item>...</item> for each db entry
    while ((rc = sqlite3_step(select_stmt)) == SQLITE_ROW) {
        Media m = (Media){
            .id             = sqlite3_column_int(select_stmt, 0),
            .title          = (const char*)sqlite3_column_text(select_stmt, 1),
            .description    = (const char*)sqlite3_column_text(select_stmt, 2),
            .path           = (const char*)sqlite3_column_text(select_stmt, 3),
            .byte_length    = sqlite3_column_int(select_stmt, 4),
            .mime_type      = (const char*)sqlite3_column_text(select_stmt, 5),
            .guid           = (const char*)sqlite3_column_text(select_stmt, 6),
            .publish_date   = (const char*)sqlite3_column_text(select_stmt, 7),
            .length_seconds = sqlite3_column_int(select_stmt, 8),
            .downloads      = sqlite3_column_int(select_stmt, 9),
        };

        pos += snprintf(res->body + pos, res->body_cap - pos, "<item>\n");
        pos += snprintf(res->body + pos, res->body_cap - pos,
                        "<itunes:episodeType>full</itunes:episodeType>\n");
        pos += snprintf(res->body + pos, res->body_cap - pos,
                        "<itunes:title>%s</itunes:title>\n", m.title);
        pos += snprintf(res->body + pos, res->body_cap - pos,
                        "<title>%s</title>\n", m.title);
        pos += snprintf(res->body + pos, res->body_cap - pos,
                        "<description><![CDATA[%s]]></description>\n",
                        m.description);
        pos += snprintf(res->body + pos, res->body_cap - pos,
                        "<itunes:summary>%s</itunes:summary>\n", m.description);
        pos += snprintf(res->body + pos, res->body_cap - pos,
                        "<enclosure length=\"%d\" type=\"%s\" "
                        "url=\"http://localhost:6900/media/%s\"/>\n",
                        m.byte_length, m.mime_type, m.guid);
        pos += snprintf(res->body + pos, res->body_cap - pos,
                        "<guid>%s</guid>\n", m.guid);
        pos += snprintf(res->body + pos, res->body_cap - pos,
                        "<pubDate>%s</pubDate>\n", m.publish_date);
        pos += snprintf(res->body + pos, res->body_cap - pos,
                        "<itunes:duration>%d</itunes:duration>\n",
                        m.length_seconds);
        pos += snprintf(res->body + pos, res->body_cap - pos,
                        "<itunes:explicit>false</itunes:explicit>\n");
        pos += snprintf(res->body + pos, res->body_cap - pos, "</item>\n");
    }

    if (rc != SQLITE_DONE) {
        assert(false);
    }

    sqlite3_finalize(select_stmt);

    pos += snprintf(res->body + pos, res->body_cap - pos, "</channel>\n");
    pos += snprintf(res->body + pos, res->body_cap - pos, "</rss>\n");

    res->body_len = pos;

    assert(pos < res->body_cap);
    res->body[pos] = '\0';
}

void media_handler(ArenaAllocator* a, sqlite3* db, const Request req,
                   Response* res, char** path_params, size_t path_params_len) {
    assert(!strncmp("/media/", req.path, strlen("/media/")));
    assert(!strcmp("GET", req.method));
    assert(path_params_len == 1);

    sqlite3_stmt* select_stmt;
    char* sql_select =
        "SELECT path, mime_type, title FROM media WHERE guid = ?1;";
    int rc = sqlite3_prepare_v2(db, sql_select, strlen(sql_select),
                                &select_stmt, NULL);
    if (rc != SQLITE_OK) {
        fprintf(stderr, "Failed to prepare (%s), \"%s\"\n", sqlite3_errstr(rc),
                sql_select);
        sqlite3_close(db);
        exit(1);
    }

    rc = sqlite3_bind_text(select_stmt, 1, path_params[0],
                           strlen(path_params[0]), NULL);
    if (rc != SQLITE_OK) {
        fprintf(stderr, "Failed to bind (%s), \"%s\"\n", sqlite3_errstr(rc),
                path_params[0]);
        sqlite3_close(db);
        exit(1);
    }

    rc = sqlite3_step(select_stmt);
    if (rc != SQLITE_ROW) {
        // 404
        fprintf(stderr, "Failed to step (%s)\n", sqlite3_errstr(rc));
        assert(false);
    }

    const char* file_path = (const char*)sqlite3_column_text(select_stmt, 0);
    const char* mime_type = (const char*)sqlite3_column_text(select_stmt, 1);
    const char* title     = (const char*)sqlite3_column_text(select_stmt, 2);

    // UPDATE table_name
    // SET column1 = value1, column2 = value2, ...
    // WHERE condition;
    sqlite3_stmt* update_stmt;
    char* sql_update =
        "UPDATE media SET downloads = downloads + 1 WHERE guid = ?1;";
    rc = sqlite3_prepare_v2(db, sql_update, strlen(sql_update), &update_stmt,
                            NULL);
    if (rc != SQLITE_OK) {
        fprintf(stderr, "Failed to prepare (%s), \"%s\"\n", sqlite3_errstr(rc),
                sql_update);
        sqlite3_close(db);
        exit(1);
    }

    rc = sqlite3_bind_text(update_stmt, 1, path_params[0],
                           strlen(path_params[0]), NULL);
    if (rc != SQLITE_OK) {
        fprintf(stderr, "Failed to bind (%s), \"%s\"\n", sqlite3_errstr(rc),
                path_params[0]);
        sqlite3_close(db);
        exit(1);
    }

    rc = sqlite3_step(update_stmt);
    if (rc != SQLITE_DONE) {
        // 404
        fprintf(stderr, "Failed to step (%s)\n", sqlite3_errstr(rc));
        assert(false);
    }

    strcpy(res->body, file_path);
    res->is_file            = true;
    res->code               = arena_strdup(a, "200");
    res->reason             = arena_strdup(a, "OK");
    res->keys[res->headers] = arena_strdup(a, "Content-Type");
    res->vals[res->headers] = arena_strdup(a, mime_type);
    res->headers++;
    res->keys[res->headers] = "Content-Disposition";
    res->vals[res->headers] = "inline";
    res->headers++;
    res->keys[res->headers] = "filename";
    res->vals[res->headers] = arena_strdup(a, title);
    res->headers++;

    sqlite3_finalize(select_stmt);
    sqlite3_finalize(update_stmt);
}

void favicon_handler(ArenaAllocator* a, sqlite3* db, const Request req,
                     Response* res, char** path_params,
                     size_t path_params_len) {
    assert(!strcmp("/favicon.ico", req.path));
    assert(!strcmp("GET", req.method));

    res->code               = arena_strdup(a, "200");
    res->reason             = arena_strdup(a, "OK");
    res->keys[res->headers] = arena_strdup(a, "Content-Type");
    res->vals[res->headers] = arena_strdup(a, "image/png");
    res->headers++;

    strcpy(res->body, "./icon.png");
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

void checked_send(int socket, const char* str) {
    size_t len     = strlen(str);
    ssize_t actual = send(socket, str, len, 0);

    if (actual == -1) {
        perror("send");
        exit(1);
    }
}

void checked_send_binary(int socket, const void* str, size_t len) {
    ssize_t actual = send(socket, str, len, 0);

    if (actual == -1) {
        perror("send");
        exit(1);
    }
}

// Returns SQLITE_DONE on success
// Any other error otherwise
int media_insert(sqlite3* db, Media m) {
    sqlite3_stmt* insert_stmt;
    char* sql_insert =
        "INSERT INTO media (title, description, path, byte_length, mime_type, "
        "guid, publish_date, length_seconds, downloads) values (?1, ?2, ?3, "
        "?4, ?5, ?6, "
        "?7, ?8, 0);";
    int rc = sqlite3_prepare_v2(db, sql_insert, strlen(sql_insert),
                                &insert_stmt, NULL);
    if (rc != SQLITE_OK) {
        fprintf(stderr, "Failed to prepare (%s), \"%s\"\n", sqlite3_errstr(rc),
                sql_insert);
        return rc;
    }

    // Bind all params
    rc = sqlite3_bind_text(insert_stmt, 1, m.title, strlen(m.title), NULL);
    if (rc != SQLITE_OK) {
        fprintf(stderr, "Failed to bind (%s), \"%s\"\n", sqlite3_errstr(rc),
                m.title);
        return rc;
    }

    rc = sqlite3_bind_text(insert_stmt, 2, m.description, strlen(m.description),
                           NULL);
    if (rc != SQLITE_OK) {
        fprintf(stderr, "Failed to bind (%s), \"%s\"\n", sqlite3_errstr(rc),
                m.description);
        return rc;
    }

    rc = sqlite3_bind_text(insert_stmt, 3, m.path, strlen(m.path), NULL);
    if (rc != SQLITE_OK) {
        fprintf(stderr, "Failed to bind (%s), \"%s\"\n", sqlite3_errstr(rc),
                m.path);
        return rc;
    }

    rc = sqlite3_bind_int(insert_stmt, 4, m.byte_length);
    if (rc != SQLITE_OK) {
        fprintf(stderr, "Failed to bind (%s), %d\n", sqlite3_errstr(rc),
                m.byte_length);
        return rc;
    }

    rc = sqlite3_bind_text(insert_stmt, 5, m.mime_type, strlen(m.mime_type),
                           NULL);
    if (rc != SQLITE_OK) {
        fprintf(stderr, "Failed to bind (%s), \"%s\"\n", sqlite3_errstr(rc),
                m.mime_type);
        return rc;
    }

    printf("Binding: %s\n", m.guid);
    rc = sqlite3_bind_text(insert_stmt, 6, m.guid, strlen(m.guid), NULL);
    if (rc != SQLITE_OK) {
        fprintf(stderr, "Failed to bind (%s), \"%s\"\n", sqlite3_errstr(rc),
                m.guid);
        return rc;
    }

    rc = sqlite3_bind_text(insert_stmt, 7, m.publish_date,
                           strlen(m.publish_date), NULL);
    if (rc != SQLITE_OK) {
        fprintf(stderr, "Failed to bind (%s), \"%s\"\n", sqlite3_errstr(rc),
                m.publish_date);
        return rc;
    }

    rc = sqlite3_bind_int(insert_stmt, 8, m.length_seconds);
    if (rc != SQLITE_OK) {
        fprintf(stderr, "Failed to bind (%s), %d\n", sqlite3_errstr(rc),
                m.length_seconds);
        return rc;
    }

    rc = sqlite3_step(insert_stmt);
    if (rc != SQLITE_DONE) {
        fprintf(stderr, "Failed to step (%s)\n", sqlite3_errstr(rc));
        return rc;
    }

    sqlite3_finalize(insert_stmt);
    return rc;
}

int main(int argc, char* argv[]) {
    int sock;
    struct sockaddr_in sin;
    int cli;
    short port;

    if (argc != 2) {
        printf("Usage: %s <port>\n", argv[0]);
        return 1;
    }

    if (1 != sscanf(argv[1], "%hd", &port)) {
        printf("Invalid port %s\n", argv[1]);
        return 1;
    }

    ArenaAllocator a = (ArenaAllocator){
        .base = malloc(4096 * 32),
        .curr = a.base,
        .max  = a.base + (4096 * 32),
    };

    sqlite3* db;
    int rc = sqlite3_open("db.db", &db);
    if (rc) {
        fprintf(stderr, "Failed to open sqlite3 db 'db.db'\n");
        sqlite3_close(db);
        exit(1);
    }

    char* err;
    char* sql_create_table = "CREATE TABLE IF NOT EXISTS media "
                             "("
                             "  id INTEGER PRIMARY KEY,"
                             "  title TEXT NOT NULL,"
                             "  description TEXT NOT NULL,"
                             "  path TEXT NOT NULL,"
                             "  byte_length INTEGER,"
                             "  mime_type TEXT NOT NULL,"
                             "  guid TEXT NOT NULL,"
                             "  publish_date TEXT NOT NULL,"
                             "  length_seconds INTEGER,"
                             "  downloads INTEGER"
                             ");";
    rc                     = sqlite3_exec(db, sql_create_table, NULL, 0, &err);
    if (rc != SQLITE_OK) {
        fprintf(stderr, "Failed to exec (%s), \"%s\"\n", err, sql_create_table);
        sqlite3_close(db);
        exit(1);
    }

    uuid_t id = {0};
    uuid_generate_random(id);
    char output[37];
    uuid_unparse_lower(id, output);

    time_t current_time;
    if (time(&current_time) == -1) {
        perror("time");
        exit(1);
    }
    struct tm* local_time = localtime(&current_time);
    if (!local_time) {
        perror("localtime");
        exit(1);
    }
    char time_buf[256] = {0};
    size_t written     = strftime(time_buf, sizeof(time_buf),
                                  "%a, %d %b %Y %H:%M:%S %z", local_time);
    if (written == 0) {
        fprintf(stderr, "Failed to write w/ strftime\n");
        exit(1);
    }

    rc = media_insert(db, (Media){
                              .title       = "violin_3",
                              .description = "description",
                              .path = "/home/jackson/Downloads/violin_3.wav",
                              .byte_length    = 1775254,
                              .mime_type      = "audio/wav",
                              .guid           = output,
                              .publish_date   = time_buf,
                              .length_seconds = 12,
                          });
    if (rc != SQLITE_DONE) {
        sqlite3_close(db);
        exit(1);
    }

    sock = socket(AF_INET, SOCK_STREAM, 0);

    if (sock < 0) {
        perror("socket");
        return 1;
    }

    sin.sin_family      = AF_INET;
    sin.sin_port        = htons(port);
    sin.sin_addr.s_addr = INADDR_ANY;

    if (bind(sock, (const struct sockaddr*)&sin, sizeof(sin)) < 0) {
        perror("bind");
        return 1;
    }

    listen(sock, 15);
    printf("Listening on port: %hd\n", port);

    struct sockaddr_in cli_in;
    socklen_t cli_len = sizeof(cli_in);
    int clisock;

    while (1) {
        struct timespec ts;
        arena_reset(&a);

        size_t recv_size = 4096 * 4;
        char* recv_buf   = arena_alloc(&a, recv_size);
        assert(recv_buf == a.base);

        clisock = accept(sock, (struct sockaddr*)&cli_in, &cli_len);
        if (clisock < 0) {
            perror("accept");
            return 1;
        }

        ssize_t actual = recv(clisock, recv_buf, recv_size, 0);

        if (actual == 0) {
            close(clisock);
        } else {
            clock_gettime(CLOCK_MONOTONIC, &ts);

            recv_buf[actual] = '\0';

            Request req           = parse_request(recv_buf);
            Response res          = {0};
            res.protocol          = arena_strdup(&a, "HTTP/1.1");
            res.keys[res.headers] = arena_strdup(&a, "Server");
            res.vals[res.headers] = arena_strdup(&a, "podcast_server/0.0.1");
            res.headers++;
            res.body_cap = 4096 * 4;
            res.body     = arena_alloc(&a, res.body_cap);

            char** path_params     = NULL;
            size_t path_params_len = 0;

            char* scratch_buf = arena_alloc(&a, 256);

            for (size_t i = 0; i < routes_len; i++) {
                bool match = match_route(&a, &req, &path_params,
                                         &path_params_len, routes + i);
                if (match == false) {
                    continue;
                }

                routes[i].handler(&a, db, req, &res, path_params,
                                  path_params_len);

                res.keys[res.headers] = arena_strdup(&a, "Connection");
                res.vals[res.headers] = arena_strdup(&a, "close");
                res.headers++;

                if (res.is_file) {
                    int fd = open(res.body, O_RDONLY);
                    if (fd < 0) {
                        perror(res.body);
                        exit(1);
                    }

                    size_t fsize = lseek(fd, 0, SEEK_END);
                    lseek(fd, 0, SEEK_SET);

                    res.keys[res.headers] = arena_strdup(&a, "Content-Length");
                    int len               = snprintf(NULL, 0, "%zu", fsize);
                    res.vals[res.headers] = arena_alloc(&a, len + 1);
                    sprintf(res.vals[res.headers], "%zu", fsize);
                    res.headers++;

                    checked_send(clisock, res.protocol);
                    checked_send(clisock, " ");
                    checked_send(clisock, res.code);
                    checked_send(clisock, " ");
                    checked_send(clisock, res.reason);
                    checked_send(clisock, "\r\n");
                    for (size_t j = 0; j < res.headers; j++) {
                        checked_send(clisock, res.keys[j]);
                        checked_send(clisock, ": ");
                        checked_send(clisock, res.vals[j]);
                        checked_send(clisock, "\r\n");
                    }
                    checked_send(clisock, "\r\n");

                    sendfile(clisock, fd, NULL, fsize);
                } else {
                    res.keys[res.headers] = arena_strdup(&a, "Content-Length");
                    int len = snprintf(NULL, 0, "%zu", res.body_len);
                    res.vals[res.headers] = arena_alloc(&a, len + 1);
                    sprintf(res.vals[res.headers], "%zu", res.body_len);
                    res.headers++;

                    checked_send(clisock, res.protocol);
                    checked_send(clisock, " ");
                    checked_send(clisock, res.code);
                    checked_send(clisock, " ");
                    checked_send(clisock, res.reason);
                    checked_send(clisock, "\r\n");
                    for (size_t j = 0; j < res.headers; j++) {
                        checked_send(clisock, res.keys[j]);
                        checked_send(clisock, ": ");
                        checked_send(clisock, res.vals[j]);
                        checked_send(clisock, "\r\n");
                    }
                    checked_send(clisock, "\r\n");
                    checked_send_binary(clisock, res.body, res.body_len);
                }

                printf("[%s] %s - %s %s - ", req.method, routes[i].path,
                       res.code, res.reason);

                goto handled;
            }

            // 404
            checked_send(clisock, "HTTP/1.1 404 Not Found");
            printf("[%s] %s - %s %s - ", req.method, req.path, "404",
                   "Not found");
        }

    handled:
        if (shutdown(clisock, SHUT_RDWR) < 0) {
            perror("shutdow&");
        }
        close(clisock);

        struct timespec ts_end;
        clock_gettime(CLOCK_MONOTONIC, &ts_end);

        double diff_sec  = (double)(ts_end.tv_sec - ts.tv_sec);
        double diff_nsec = (double)(ts_end.tv_nsec - ts.tv_nsec);

        double total_ms = diff_sec * 1000.0 + diff_nsec / 1e6;

        printf("%.3f ms\n", total_ms);
    }

    shutdown(sock, SHUT_RDWR);
    close(sock);
    free(a.base);
    sqlite3_close(db);
}
