import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { api } from "@/api/client";
import type { Campaign, CampaignInput, Invite, Member } from "@/api/types";

export const campaignKeys = {
  gm: ["campaigns", "gm"] as const,
  joined: ["campaigns", "joined"] as const,
  detail: (id: string) => ["campaigns", id] as const,
  members: (id: string) => ["campaigns", id, "members"] as const,
  invites: (id: string) => ["campaigns", id, "invites"] as const,
};

/** Campaigns the user runs as game master. */
export function useGmCampaigns() {
  return useQuery({ queryKey: campaignKeys.gm, queryFn: () => api<Campaign[]>("/campaigns") });
}

/** Campaigns the user plays in. */
export function useJoinedCampaigns() {
  return useQuery({ queryKey: campaignKeys.joined, queryFn: () => api<Campaign[]>("/campaigns/joined") });
}

export function useCampaign(id: string) {
  return useQuery({ queryKey: campaignKeys.detail(id), queryFn: () => api<Campaign>(`/campaigns/${id}`) });
}

export function useMembers(id: string) {
  return useQuery({ queryKey: campaignKeys.members(id), queryFn: () => api<Member[]>(`/campaigns/${id}/members`) });
}

/** Only the game master may list invites: pass enabled=false for players. */
export function useInvites(id: string, enabled: boolean) {
  return useQuery({
    queryKey: campaignKeys.invites(id),
    queryFn: () => api<Invite[]>(`/campaigns/${id}/invites`),
    enabled,
  });
}

export function useCreateCampaign() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (input: CampaignInput) => api<Campaign>("/campaigns", { method: "POST", body: input }),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: campaignKeys.gm }),
  });
}

export function useJoinCampaign() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (code: string) => api<Campaign>("/campaigns/join", { method: "POST", body: { code } }),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: campaignKeys.joined }),
  });
}

export function useCreateInvite(id: string) {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: () => api<Invite>(`/campaigns/${id}/invites`, { method: "POST" }),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: campaignKeys.invites(id) }),
  });
}
