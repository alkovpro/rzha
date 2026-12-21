import sys
import time
from time import tzname, timezone, altzone, daylight
from _datetime import datetime, timedelta, timezone as fixed_zone
from format_slice import TimeFormat


def run(batch):
    time.tzset()
    formatter = TimeFormat()
    for line in batch.splitlines():
        local = time.localtime(int(line))
        summer = local.tm_isdst
        name = tzname[summer]
        west = altzone if daylight and summer else timezone
        assert local.tm_zone == name
        assert local.tm_gmtoff == -west
        zone = fixed_zone(timedelta(seconds=-west), name)
        formatter.timezone = zone
        formatter.data = datetime(local.tm_year, local.tm_mon, local.tm_mday,
                                  local.tm_hour, local.tm_min, local.tm_sec, tzinfo=zone)
        print((formatter.data.isoformat(), formatter.T(), formatter.O(), formatter.Z()))


run(sys.stdin.read())
