import os
import argparse

def getFiles() -> tuple[str, str, bool] | None:
    parser = argparse.ArgumentParser()

    parser.add_argument("msg_file_path", help="path to watched file")
    parser.add_argument("tolr_file_path", help="path to time file")
    parser.add_argument("--debug")
    args =  parser.parse_args()

    msg_file_path: str = args.msg_file_path
    tolr_file_path: str = args.tolr_file_path
    debug: bool = args.debug

    if debug:
        print(f"{msg_file_path = }")
        print(f"{tolr_file_path = }")

    if any(not os.path.exists(fpath) for fpath in (msg_file_path, tolr_file_path)):
        return None
        # print(f"file {msg_file_path} not found!")
    
    return (msg_file_path, tolr_file_path, debug)
