"""Native syscall checks for the public browser's exact deny-network profile."""

import argparse
import hashlib
import json
import socket
import tempfile
from pathlib import Path

import _bootstrap  # noqa: F401 - resolve first-party packages

from helpers.boundary_probe import bounded

SOURCE = r"""
#include <arpa/inet.h>
#include <errno.h>
#include <fcntl.h>
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/socket.h>
#include <sys/wait.h>
#include <unistd.h>
static bool denied_open(const char *path,int flags) {
  errno=0;int fd=open(path,flags,0600);bool denied=fd<0&&(errno==EPERM||errno==EACCES);if(fd>=0)close(fd);return denied;
}
static bool denied_connect(int port,const char *address) {
  int fd=socket(AF_INET,SOCK_STREAM,0);if(fd<0)return errno==EPERM||errno==EACCES;
  fcntl(fd,F_SETFL,O_NONBLOCK);struct sockaddr_in target={0};target.sin_family=AF_INET;target.sin_port=htons(port);inet_pton(AF_INET,address,&target.sin_addr);
  int result=connect(fd,(struct sockaddr *)&target,sizeof(target));int error=errno;close(fd);return result<0&&(error==EPERM||error==EACCES);
}
int main(int argc,char **argv) {
  if(argc!=4)return 2;
  bool read_denied=denied_open(argv[1],O_RDONLY),write_denied=denied_open(argv[1],O_WRONLY);
  bool loopback=denied_connect(atoi(argv[2]),"127.0.0.1"),external=denied_connect(443,"1.1.1.1");
  int fd=open(argv[3],O_CREAT|O_RDWR,0600);bool scratch=fd>=0;if(fd>=0)close(fd);
  pid_t child=fork();if(child==0){execl("/bin/sh","sh","-c","exit 0",NULL);_exit(errno==EPERM||errno==EACCES?77:78);}int status=0;bool shell=child>0&&waitpid(child,&status,0)==child&&WIFEXITED(status)&&WEXITSTATUS(status)==77;
  printf("{\"unrelated_read_denied\":%s,\"unrelated_write_denied\":%s,\"loopback_denied\":%s,\"public_direct_socket_denied\":%s,\"private_scratch_allowed\":%s,\"shell_exec_denied\":%s}\n",read_denied?"true":"false",write_denied?"true":"false",loopback?"true":"false",external?"true":"false",scratch?"true":"false",shell?"true":"false");
  return read_denied&&write_denied&&loopback&&external&&scratch&&shell?0:1;
}
"""


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--node", type=Path, required=True)
    parser.add_argument("--report", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    module = root / "mcp/src/angular_check/browser_profile.mjs"
    env = {"PATH": "/usr/bin:/bin", "LC_ALL": "C"}
    with (
        tempfile.TemporaryDirectory(prefix="gents-public-boundary-") as temporary,
        socket.socket() as listener,
    ):
        folder = Path(temporary).resolve()
        runtime, profile = folder / "runtime", folder / "profile"
        runtime.mkdir()
        profile.mkdir()
        private = folder / "private.txt"
        private.write_text("synthetic private sentinel")
        source, binary = runtime / "probe.c", runtime / "chrome-headless-shell"
        source.write_text(SOURCE)
        bounded(
            ["/usr/bin/clang", "-Wall", "-Werror", str(source), "-o", str(binary)],
            env=env,
        )
        listener.bind(("127.0.0.1", 0))
        listener.listen(1)
        code = f"import {{publicBrowserProfile}} from {json.dumps(module.as_uri())};process.stdout.write(publicBrowserProfile(...JSON.parse(process.argv[1])));"
        policy = bounded(
            [
                str(args.node.resolve(strict=True)),
                "--input-type=module",
                "-e",
                code,
                json.dumps([str(binary), str(profile)]),
            ],
            env=env,
        ).decode()
        observed = json.loads(
            bounded(
                [
                    "/usr/bin/sandbox-exec",
                    "-p",
                    policy,
                    str(binary),
                    str(private),
                    str(listener.getsockname()[1]),
                    str(profile / "allowed"),
                ],
                env=env,
            )
        )
        assert len(observed) == 6 and all(observed.values()), observed
        assert private.read_text() == "synthetic private sentinel"
        report = {
            "scope": "Actual OS syscall denials, independent of Playwright interception; synthetic sentinels only",
            "profile_source_sha256": hashlib.sha256(module.read_bytes()).hexdigest(),
            "profile_sha256": hashlib.sha256(policy.encode()).hexdigest(),
            "checks": observed,
            "model_calls": 0,
            "provider_cost_usd": 0,
        }
        args.report.parent.mkdir(parents=True, exist_ok=True)
        args.report.write_text(json.dumps(report, indent=2) + "\n")
        print(json.dumps(report))


if __name__ == "__main__":
    main()
