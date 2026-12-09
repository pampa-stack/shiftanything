#!/usr/bin/env python3
"""HTTPS locale per la prova #497: serve una cartella su 127.0.0.1 con un certificato fatto per la prova.
Uso: server.py CARTELLA CERT KEY PORTA LOG"""
import http.server
import ssl
import sys
from functools import partial

folder, cert, key, port, log = sys.argv[1:6]
logfile = open(log, "a", buffering=1)


class Handler(http.server.SimpleHTTPRequestHandler):
    def log_message(self, fmt, *args):
        logfile.write(f"{self.command} {self.path} -> {args[1] if len(args) > 1 else ''}\n")


server = http.server.ThreadingHTTPServer(("127.0.0.1", int(port)), partial(Handler, directory=folder))
context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
context.load_cert_chain(cert, key)
server.socket = context.wrap_socket(server.socket, server_side=True)
server.serve_forever()
