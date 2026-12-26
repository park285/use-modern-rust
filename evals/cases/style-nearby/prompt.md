Add the missing payload accessor to Reader in src/lib.rs. It should do for Part::Payload what the header and footer accessors do for their parts. Keep existing callers working.
