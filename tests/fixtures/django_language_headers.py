import sys
from django.utils.translation.trans_real import parse_accept_lang_header


def run(text):
    for header in text.split("\n")[:-1]:
        print(parse_accept_lang_header(header))


run(sys.stdin.read())
