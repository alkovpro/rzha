print("entry starts")
from greetings import greet as welcome
import greetings as messages
import greetings as messages
from salutation import wrap
from salutation.formatting import LEFT as opening_marker
LABEL = "entry module has its own binding"

print(welcome("Django research"))
print(messages.LABEL)
print(messages.greet("native imports"))
print(wrap("done"))
