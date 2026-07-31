#include <arpa/inet.h>
#include <netinet/in.h>
#include <signal.h>
#include <stdio.h>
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

int main(int argc, char* argv[]) {
    signal(SIGINT, cleanup);

    const int port = 8082;
    sock           = socket(AF_INET, SOCK_STREAM, 0);

    if (sock < 0) {
        perror("socket");
        return 1;
    }

    struct sockaddr_in sin = (struct sockaddr_in){
        .sin_family      = AF_INET,
        .sin_port        = htons(port),
        .sin_addr.s_addr = INADDR_ANY,
    };

    if (bind(sock, (const struct sockaddr*)&sin, sizeof(sin)) < 0) {
        perror("bind");
        return 1;
    }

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

    printf("Client sent the following request:\n");
    puts(recv_buffer);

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
