#!/usr/bin/python3

import argparse
import os
import datetime
import lib

def main():

    msg_file_path, tolr_file_path, debug = lib.getFiles()

    with open(msg_file_path, "r") as msg_file, open(tolr_file_path, "w") as tolr_file:
        msg = msg_file.read()
        now = datetime.datetime.now().timestamp()
        tolr_file.write(str(now))

        if debug:
            print(f"{now = }")

        print(msg)



if __name__ == "__main__":
    main()

