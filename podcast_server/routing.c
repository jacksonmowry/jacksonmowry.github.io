#include <arpa/inet.h>
#include <assert.h>
#include <errno.h>
#include <netinet/in.h>
#include <signal.h>
#include <stdbool.h>
#include <stdcountof.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <sys/un.h>
#include <unistd.h>

int sock = -1;

void cleanup(int sig) {
    if (sock >= 0) {
        shutdown(sock, SHUT_RDWR);
        close(sock);
    }
}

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

typedef struct Route {
    const char* path;
    const char* method;
    void (*handler)(const Request, char** path_params, size_t path_params_len);
} Route;

Route routes[] = {
    (Route){
        .path    = "/feed.xml",
        .method  = "GET",
        .handler = NULL,
    },
    (Route){
        .path    = "/media/{id}",
        .method  = "GET",
        .handler = NULL,
    },
    (Route){
        .path    = "/favicon.ico",
        .method  = "GET",
        .handler = NULL,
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

    const int port         = 8082;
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
            break;
        }
    }

    printf("Listening on http://127.0.0.1:%d\n", ntohs(sin.sin_port));

    listen(sock, 15);
    struct sockaddr_in cli_in;
    socklen_t cli_len = sizeof(cli_in);
    int clisock;

    clisock = accept(sock, (struct sockaddr*)&cli_in, &cli_len);
    if (clisock < 0) {
        perror("accept");
        return 1;
    }

    char recv_buffer[4096] = {0};
    ssize_t bytes_recv     = recv(clisock, recv_buffer, sizeof(recv_buffer), 0);
    if (bytes_recv == 0) {
        puts("Client connection closed early");
    } else if (bytes_recv == -1) {
        puts("Client connection error");
    }

    Request req = parse_request(recv_buffer);
    for (size_t route = 0; route < routes_len; route++) {
        printf("Attempting to match %s and %s\n", routes[route].path, req.path);
        bool match = match_route(&routes[route], &req);

        if (match) {
            // Now we can parse out any path params
            char** path_params     = NULL;
            size_t num_path_params = 0;

            parse_path_params(&routes[route], &req, &path_params,
                              &num_path_params);

            // This is where we'll call the handler once it's implemented
            // For now we'll just log the request
            printf("%s %s %s\n", req.method, req.path, req.protocol);
            for (size_t i = 0; i < req.headers; i++) {
                printf("%s: %s\n", req.keys[i], req.vals[i]);
            }
            for (size_t i = 0; i < num_path_params; i++) {
                printf("path_params[%zu]: %s\n", i, path_params[i]);

                free(path_params[i]);
            }

            free(path_params);

            break;
        }
    }

    const char* data_out = "HTTP/1.1 OK 200";
    ssize_t actual       = send(clisock, data_out, strlen(data_out), 0);

    if (actual == -1) {
        perror("send");
    }

    if (shutdown(clisock, SHUT_RDWR) < 0) {
        perror("shutdow&");
    }
    close(clisock);

    shutdown(sock, SHUT_RDWR);
    close(sock);

    return 0;
}
