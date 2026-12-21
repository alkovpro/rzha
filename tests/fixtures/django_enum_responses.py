import sys
from statuses import Status
from removal import conditional_content_removal
from response_types import Request, make_response


def run(text):
    for row in text.splitlines():
        code, method, mode, payload = row.split("\t")
        status = Status(int(code))
        request = Request()
        request.method = method
        response = make_response(status, mode == "stream", payload.encode("utf-8"))
        result = conditional_content_removal(request, response)
        assert result is response
        if response.streaming:
            body = tuple(response.streaming_content)
        else:
            body = response.content
        print((int(result.status_code), body))


run(sys.stdin.read())
