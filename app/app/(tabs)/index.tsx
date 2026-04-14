import { useState, useRef, useCallback, useMemo } from 'react';
import {
  View,
  Text,
  FlatList,
  StyleSheet,
  ActivityIndicator,
  RefreshControl,
} from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import { useFocusEffect, useRouter } from 'expo-router';
import { useAuth } from '@/contexts/AuthContext';
import { getFeed, getDiscoverFeed, toggleLike, toggleFollow } from '@/services/feed';
import { useFeedRealtime, type LikePayload, type CommentPayload } from '@/lib/realtime';
import { AppBar } from '@/components/AppBar';
import { ProjectCard } from '@/components/ProjectCard';
import { ErrorState } from '@/components/ErrorState';
import { colors, spacing } from '@/constants/Colors';
import { fonts } from '@/constants/Typography';
import { shareProject } from '@/utils/share';
import type { FeedItem } from '@/types/database';

export default function FeedScreen() {
  const { user } = useAuth();
  const router = useRouter();
  const [items, setItems] = useState<FeedItem[]>([]);
  const [page, setPage] = useState(0);
  const [loading, setLoading] = useState(true);
  const [refreshing, setRefreshing] = useState(false);
  const [loadingMore, setLoadingMore] = useState(false);
  const [hasMore, setHasMore] = useState(true);
  const [isDiscover, setIsDiscover] = useState(false);
  const [initialLoadError, setInitialLoadError] = useState(false);
  const hasLoadedOnce = useRef(false);

  const loadFeed = useCallback(
    async (
      pageNum: number,
      replace: boolean,
      discoverMode?: boolean,
      showErrorState = false,
    ): Promise<boolean> => {
      if (!user) return false;
      const useDiscover = discoverMode ?? isDiscover;
      try {
        let data: FeedItem[];

        if (pageNum === 0 && !useDiscover) {
          data = await getFeed(user.id, 0);
          if (data.length === 0) {
            data = await getDiscoverFeed(user.id, 0);
            setIsDiscover(true);
          }
        } else {
          const fetcher = useDiscover ? getDiscoverFeed : getFeed;
          data = await fetcher(user.id, pageNum);
        }

        if (data.length < 10) setHasMore(false);

        setItems((prev) => (replace ? data : [...prev, ...data]));
        return true;
      } catch (err) {
        console.error('Failed to load feed:', err);
        if (showErrorState) setInitialLoadError(true);
        return false;
      }
    },
    [user, isDiscover],
  );

  useFocusEffect(
    useCallback(() => {
      let mounted = true;

      setPage(0);
      setHasMore(true);
      setIsDiscover(false);
      setInitialLoadError(false);

      if (!hasLoadedOnce.current) {
        setLoading(true);
      }

      loadFeed(0, true, false, !hasLoadedOnce.current).finally(() => {
        if (mounted) {
          setLoading(false);
          hasLoadedOnce.current = true;
        }
      });

      return () => {
        mounted = false;
      };
    }, [loadFeed]),
  );

  const handleRefresh = useCallback(async () => {
    setRefreshing(true);
    setPage(0);
    setHasMore(true);
    setIsDiscover(false);
    await loadFeed(0, true, false);
    setRefreshing(false);
  }, [loadFeed]);

  const handleRetry = useCallback(async () => {
    setLoading(true);
    setInitialLoadError(false);
    await loadFeed(0, true, undefined, true);
    setLoading(false);
  }, [loadFeed]);

  const handleEndReached = useCallback(async () => {
    if (!hasMore || loadingMore) return;
    setLoadingMore(true);
    const nextPage = page + 1;
    const loaded = await loadFeed(nextPage, false);
    if (loaded) setPage(nextPage);
    setLoadingMore(false);
  }, [hasMore, loadingMore, page, loadFeed]);

  const handleLike = useCallback(
    (projectId: string) => {
      if (!user) return;

      setItems((prev) =>
        prev.map((item) =>
          item.id === projectId
            ? {
                ...item,
                user_has_liked: !item.user_has_liked,
                like_count: item.user_has_liked
                  ? item.like_count - 1
                  : item.like_count + 1,
              }
            : item,
        ),
      );

      toggleLike(user.id, projectId).catch(() => {
        setItems((prev) =>
          prev.map((item) =>
            item.id === projectId
              ? {
                  ...item,
                  user_has_liked: !item.user_has_liked,
                  like_count: item.user_has_liked
                    ? item.like_count - 1
                    : item.like_count + 1,
                }
              : item,
          ),
        );
      });
    },
    [user],
  );

  const handleFollow = useCallback(
    (authorId: string) => {
      if (!user) return;

      setItems((prev) =>
        prev.map((item) =>
          item.profiles.id === authorId
            ? { ...item, user_is_following: !item.user_is_following }
            : item,
        ),
      );

      toggleFollow(user.id, authorId).catch(() => {
        setItems((prev) =>
          prev.map((item) =>
            item.profiles.id === authorId
              ? { ...item, user_is_following: !item.user_is_following }
              : item,
          ),
        );
      });
    },
    [user],
  );

  const handleShare = useCallback(async (project: FeedItem) => {
    await shareProject(project.title, project.profiles.handle, project.id);
  }, []);

  const currentUserId = user?.id;
  const projectIds = useMemo(() => items.map((i) => i.id), [items]);

  const handleLikeRealtime = useCallback(
    (payload: LikePayload) => {
      const row = (payload.eventType === 'DELETE' ? payload.old : payload.new) as Partial<{ user_id: string; project_id: string }>;
      const pid = row.project_id;
      const actorId = row.user_id;
      if (!pid) return;
      const delta = payload.eventType === 'INSERT' ? 1 : payload.eventType === 'DELETE' ? -1 : 0;
      if (delta === 0) return;
      setItems((prev) =>
        prev.map((item) => {
          if (item.id !== pid) return item;
          const patched: FeedItem = {
            ...item,
            like_count: Math.max(0, item.like_count + delta),
          };
          if (actorId === currentUserId) {
            patched.user_has_liked = delta === 1;
          }
          return patched;
        }),
      );
    },
    [currentUserId],
  );

  const handleCommentRealtime = useCallback(
    (payload: CommentPayload) => {
      const row = (payload.eventType === 'DELETE' ? payload.old : payload.new) as Partial<{ project_id: string }>;
      const pid = row.project_id;
      if (!pid) return;
      const delta = payload.eventType === 'INSERT' ? 1 : payload.eventType === 'DELETE' ? -1 : 0;
      if (delta === 0) return;
      setItems((prev) =>
        prev.map((item) =>
          item.id === pid
            ? { ...item, comment_count: Math.max(0, item.comment_count + delta) }
            : item,
        ),
      );
    },
    [],
  );

  useFeedRealtime(projectIds, {
    onLikeChange: handleLikeRealtime,
    onCommentChange: handleCommentRealtime,
  });

  const renderItem = useCallback(
    ({ item }: { item: FeedItem }) => (
      <ProjectCard
        project={item}
        isFollowing={item.user_is_following}
        isOwnProject={item.user_id === user?.id}
        onLike={() => handleLike(item.id)}
        onFollow={() => handleFollow(item.profiles.id)}
        onShare={() => handleShare(item)}
        onPress={() => router.push({ pathname: '/project/[id]', params: { id: item.id } })}
        onAuthorPress={() => router.push({ pathname: '/[handle]', params: { handle: item.profiles.handle } })}
      />
    ),
    [handleLike, handleFollow, handleShare, router, user?.id],
  );

  const keyExtractor = useCallback((item: FeedItem) => item.id, []);

  const renderFooter = useCallback(() => {
    if (!loadingMore) return null;
    return (
      <View style={styles.footer}>
        <ActivityIndicator size="small" color={colors.accent} />
      </View>
    );
  }, [loadingMore]);

  const renderEmpty = useCallback(() => {
    if (loading) return null;
    return (
      <View style={styles.empty}>
        <Text style={styles.emptyTitle}>Nothing here yet</Text>
        <Text style={styles.emptyBody}>
          Follow some builders or check back later — new projects show up here.
        </Text>
      </View>
    );
  }, [loading]);

  const content =
    initialLoadError && !loading && items.length === 0 ? (
      <ErrorState onRetry={handleRetry} />
    ) : loading ? (
      <View style={styles.loading}>
        <ActivityIndicator size="large" color={colors.accent} />
      </View>
    ) : (
      <FlatList
        data={items}
        keyExtractor={keyExtractor}
        renderItem={renderItem}
        ListFooterComponent={renderFooter}
        ListEmptyComponent={renderEmpty}
        showsVerticalScrollIndicator={false}
        contentContainerStyle={styles.listContent}
        onEndReached={handleEndReached}
        onEndReachedThreshold={0.5}
        refreshControl={
          <RefreshControl
            refreshing={refreshing}
            onRefresh={handleRefresh}
            tintColor={colors.accent}
          />
        }
      />
    );

  return (
    <SafeAreaView style={styles.container} edges={['top']}>
      <AppBar title="artemys" />
      {content}
    </SafeAreaView>
  );
}

const styles = StyleSheet.create({
  container: {
    flex: 1,
    backgroundColor: colors.bg,
  },
  loading: {
    flex: 1,
    alignItems: 'center',
    justifyContent: 'center',
  },
  footer: {
    paddingVertical: spacing.lg,
    alignItems: 'center',
  },
  listContent: {
    paddingTop: spacing.xs,
    paddingBottom: spacing.xl,
  },
  empty: {
    paddingTop: 80,
    paddingHorizontal: spacing.xl,
    alignItems: 'center',
  },
  emptyTitle: {
    fontFamily: fonts.display,
    fontSize: 18,
    color: colors.text.primary,
    marginBottom: spacing.sm,
  },
  emptyBody: {
    fontFamily: fonts.body,
    fontSize: 14,
    color: colors.text.secondary,
    textAlign: 'center',
    lineHeight: 20,
  },
});
