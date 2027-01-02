"""MVP-01. Dispatch order for one installed village and its private controls."""

FORMATION = (14,) * 3 + (4,) * 6
CATALOG = (14,)
RESERVE = (14, 4, 4) * 3 + (14,)
TALK = (14,) * 3
OPENING = RESERVE + (14, 14, 4, 4) + (14,) * 15
DAY = RESERVE + (14,) * 6 + TALK
# The opening and the day-30 closure each query the presentation catalog.
MONTH = CATALOG + OPENING + DAY * 29 + CATALOG
# Day two has two speech windows from the same settled cut. Only one day
# three is re-evaluated, as the autonomous month already retains the other.
NEWS = DAY + TALK + DAY

# Locate after days 5, 10 and 15. Reserve the following day and pause with
# the selected trip, its capabilities and the departure notice outstanding.
MIDNIGHT = CATALOG + OPENING + DAY * 4 + CATALOG + (DAY * 5 + CATALOG) * 2
PENDING = MIDNIGHT + RESERVE + (14,) * 3
# Settle day 16 and publish its notice and catalog. Locate again after day 20.
AFTER = (14,) * 11 + DAY * 4 + CATALOG + DAY * 10 + CATALOG
FOCUSED = PENDING + AFTER
