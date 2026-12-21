class IncrementalNewlineDecoder:
    def __init__(self, decoder, translate, errors="strict"):
        self.decoder = decoder
        self.translate = bool(translate)
        self.pending = False
        self.seen = 0

    def decode(self, input, final=False):
        text = input if self.decoder is None else self.decoder.decode(input, final)
        if not isinstance(text, str):
            raise TypeError("decoder should return a string result, not '" + type(text).__name__ + "'")
        if self.pending and (text or final):
            text = "\r" + text
            self.pending = False
        if not final and text.endswith("\r"):
            text = text[:-1]
            self.pending = True
        # Remove pairs before looking for stand-alone CR and LF.
        singles = text
        flags = self.seen
        if "\r\n" in text:
            flags |= 4
            singles = text.replace("\r\n", "")
        if "\r" in singles:
            flags |= 2
        if "\n" in singles:
            flags |= 1
        self.seen = flags
        if self.translate:
            return text.replace("\r\n", "\n").replace("\r", "\n")
        return text

    def getstate(self):
        if self.decoder is None:
            return (b"", int(self.pending))
        buf, flag = self.decoder.getstate()
        return (buf, flag * 2 + int(self.pending))

    def setstate(self, state):
        buf, flag = state
        self.pending = bool(flag & 1)
        if self.decoder is not None:
            self.decoder.setstate((buf, flag // 2))

    def reset(self):
        self.pending = False
        self.seen = 0
        if self.decoder is not None:
            self.decoder.reset()

    @property
    def newlines(self):
        return (None, "\n", "\r", ("\r", "\n"), "\r\n", ("\n", "\r\n"), ("\r", "\r\n"), ("\r", "\n", "\r\n"))[self.seen]
