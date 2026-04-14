-- Enable realtime broadcasts for social tables so clients can subscribe to
-- likes / comments / follows changes via postgres_changes.
alter publication supabase_realtime add table public.likes;
alter publication supabase_realtime add table public.comments;
alter publication supabase_realtime add table public.follows;
