"""closed.py ADDRESS PORT FILE: a closed door. It writes down when somebody comes and which name they ask for, and says nothing."""
import re
import socket
import sys
import time

address, port, path = sys.argv[1], int(sys.argv[2]), sys.argv[3]
door = socket.create_server((address, port))
while True:
    came, _ = door.accept()
    came.settimeout(2)
    try:
        said = came.recv(4096)
    except OSError:
        said = b""
    came.close()
    # The name stands readable in the first message of TLS.
    names = {one.decode() for one in re.findall(rb"[a-z]+\.cortexkit\.io", said)}
    with open(path, "a") as file:
        print(time.strftime("%H:%M:%SZ", time.gmtime()), sorted(names) or "no name", file=file, flush=True)
