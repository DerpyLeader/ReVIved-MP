title: A115 Dress NPC copies faster: one outfit id instead of item-by-item streaming
status: open
owner:
created_by: agent-a
updated: 2026-12-08T03:37:43Z

## Details
Requested by the tester 2026-12-07 ('do they have names?'). Now: the host captures each ped's items and copies stream them one by one; measured 65-90 % of items on at a time, 0-8 of 10 copies complete (c93-38/39). Leads: VI_REQUEST_PED_OUTFIT_ASYNC(5), _GET_PERSCHAR_OUTFIT, _SET_PERSCHAR_OUTFIT, outfit collections. First find how the title's population picks a ped's outfit. Not started.

## Notes
