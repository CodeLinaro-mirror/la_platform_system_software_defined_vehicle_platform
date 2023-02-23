#include <errno.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/select.h>
#include <sys/socket.h>
#include <unistd.h>

#include "vm_sockets.h"

#define MAX(x, y) (((x) > (y)) ? (x) : (y))
#define BUFFER_SIZE 4096
#define CLIENT_QUEUE_SIZE 100

// CID and port to which all bytes are to be forwarded
int fwd_cid;
int fwd_port;

int setupServerSocket(sockaddr_vm& addr) {
  int vsock_socket = socket(AF_VSOCK, SOCK_STREAM, 0);

  if (vsock_socket == -1) {
    printf("Failed to create server VSOCK socket, ERROR = %s\n",
           strerror(errno));
    return -1;
  }

  if (bind(vsock_socket, reinterpret_cast<sockaddr*>(&addr), sizeof(addr)) !=
      0) {
    printf("Failed to bind to server VSOCK socket, ERROR = %s\n",
           strerror(errno));
    return -1;
  }

  if (listen(vsock_socket, CLIENT_QUEUE_SIZE) != 0) {
    printf("Failed to listen on server VSOCK socket, ERROR = %s\n",
           strerror(errno));
    return -1;
  }

  return vsock_socket;
}

void closeFileDescriptor(int fd) {
  close(fd);
  shutdown(fd, SHUT_RDWR);
}

// transfers a max of BUFFER_SIZE bytes between a source file descriptor and a
// destination file descriptor. Returns true on success, false otherwise
bool transferBytes(int src_fd, int dst_fd) {
  char buf[BUFFER_SIZE];
  int readBytes = read(src_fd, buf, BUFFER_SIZE);
  if (readBytes <= 0) {
    return false;
  }
  int writtenBytes = write(dst_fd, buf, readBytes);
  return writtenBytes >= 0;
}

// Handles a client requesting to connect with the forwarding address
void* handleConnection(void* args) {
  int client_sock = *((int*)args);
  int server_sock = socket(AF_VSOCK, SOCK_STREAM, 0);

  if (server_sock < 0) {
    printf("Failed to create forwarding VSOCK socket, ERROR = %s\n",
           strerror(errno));
    closeFileDescriptor(server_sock);
    closeFileDescriptor(client_sock);
    delete ((int*)args);
    return nullptr;
  }

  sockaddr_vm fwd_addr{};
  fwd_addr.svm_family = AF_VSOCK;
  fwd_addr.svm_cid = fwd_cid;
  fwd_addr.svm_port = fwd_port;

  if (connect(server_sock, reinterpret_cast<sockaddr*>(&fwd_addr),
              sizeof(fwd_addr)) < 0) {
    printf("Failed to connect to forwarding vsock socket, ERROR = %s\n",
           strerror(errno));
    closeFileDescriptor(server_sock);
    closeFileDescriptor(client_sock);
    delete ((int*)args);
    return nullptr;
  }

  bool connected = true;

  while (connected) {
    fd_set file_descriptors;
    FD_ZERO(&file_descriptors);
    FD_SET(client_sock, &file_descriptors);
    FD_SET(server_sock, &file_descriptors);

    int rv = select(MAX(client_sock, server_sock) + 1, &file_descriptors, nullptr, nullptr,
                    nullptr);
    if (rv == -1) {
      printf("ERROR in Select!. Error = %s\n", strerror(errno));
      break;
    }

    if (FD_ISSET(client_sock, &file_descriptors)) {
      // transfer bytes from client to forward address
      connected = transferBytes(client_sock, server_sock);
    }

    if (FD_ISSET(server_sock, &file_descriptors)) {
      // transfer bytes from forward address to client
      connected = transferBytes(server_sock, client_sock);
    }
  }

  closeFileDescriptor(client_sock);
  closeFileDescriptor(server_sock);

  delete ((int*)args);
  return nullptr;
}

int main(int argc, char** argv) {
  if (argc != 4) {
    printf(
        "Wrong usage of proxy. Please enter:\n 1) The port number to be used "
        "for the proxy\n2) The CID of the service to which requests are "
        "forwarded\n3) The port of the service to which requests are "
        "forwarded\n");
    return -1;
  }

  sockaddr_vm addr{};
  addr.svm_family = AF_VSOCK;
  addr.svm_cid = 2;
  addr.svm_port = atoi(argv[1]);

  fwd_cid = atoi(argv[2]);
  fwd_port = atoi(argv[3]);

  int proxy_socket = setupServerSocket(addr);

  if (proxy_socket == -1) {
    printf("Failed to set up proxy server VSOCK socket, ERROR = %s\n",
           strerror(errno));
    return -1;
  }

  int client_sock;
  int len = sizeof(addr);

  while (true) {
    if ((client_sock = accept(proxy_socket, reinterpret_cast<sockaddr*>(&addr),
                              reinterpret_cast<socklen_t*>(&len))) < 0) {
      printf("Failed to accept VSOCK connection, ERROR = %s\n",
             strerror(errno));
      closeFileDescriptor(client_sock);
      continue;
    }

    pthread_t thread_id;
    int* client_arg = new int(client_sock);

    pthread_create(&thread_id, nullptr, handleConnection, (void*)client_arg);
    pthread_detach(thread_id);
  }

  closeFileDescriptor(proxy_socket);
  return 0;
}

