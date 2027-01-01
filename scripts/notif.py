#!/usr/bin/python3

import argparse
import os
import lib

def main():
    if not (fs := lib.getFiles()):
        raise FileNotFoundError("files not found")

    msg_file_path, tolr_file_path, debug = fs

    mtime = os.path.getmtime(msg_file_path)

    tolr: float
    with open(tolr_file_path) as file:
        tolr = float(file.read())
        if debug:
            print(f"{tolr = }")

    if mtime > tolr:
        print("(!)")
    else:
        print("(.)")



if __name__ == "__main__":
    main()

