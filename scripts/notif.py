#!/usr/bin/python3

import argparse
import os
import lib

def main():
    msg_file_path, tolr_file_path, debug = lib.getFiles()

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

