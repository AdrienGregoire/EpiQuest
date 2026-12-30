/*
 ** EPITECH PROJECT, 2026
 ** maps.ts
 ** File description:
 ** maps, layers and pawns API hooks
*/

import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { api } from "@/api/client";

export type MapEdge = { x: number; y: number; orientation: "horizontal" | "vertical" } & (
  | { kind: "wall" }
  | { kind: "door"; state: "open" | "closed" }
);
export type MapSummary = {
  id: string;
  name: string;
  width: number;
  height: number;
  grid_size: number;
  background_url: string | null;
};
export type GameMap = MapSummary & { walls: MapEdge[] };
export type Layer = { id: string; name: string; z_index: number; visible: boolean };
export type Pawn = {
  id: string;
  layer_id: string | null;
  name: string;
  x: number;
  y: number;
  size: number;
  visible_to_players: boolean;
};
export type MapInput = { name: string; width: number; height: number; background_url?: string };

const mapsPath = (campaignId: string) => `/campaigns/${campaignId}/maps`;
const mapsKey = (campaignId: string) => ["campaigns", campaignId, "maps"] as const;

export function useMaps(campaignId: string) {
  return useQuery({ queryKey: mapsKey(campaignId), queryFn: () => api<MapSummary[]>(mapsPath(campaignId)) });
}

export function useCreateMap(campaignId: string) {
  const client = useQueryClient();

  return useMutation({
    mutationFn: (input: MapInput) => api<GameMap>(mapsPath(campaignId), { method: "POST", body: input }),
    onSuccess: () => client.invalidateQueries({ queryKey: mapsKey(campaignId) }),
  });
}

export function useMapEditor(campaignId: string, mapId: string) {
  const client = useQueryClient();
  const path = `${mapsPath(campaignId)}/${mapId}`;
  const key = [...mapsKey(campaignId), mapId] as const;
  const layersKey = [...key, "layers"] as const;
  const pawnsKey = [...key, "pawns"] as const;
  const scope = { id: `map-${mapId}` };
  const refresh = () => client.invalidateQueries({ queryKey: key, exact: true });

  const map = useQuery({ queryKey: key, queryFn: () => api<GameMap>(path), refetchOnWindowFocus: false });
  const layers = useQuery({ queryKey: layersKey, queryFn: () => api<Layer[]>(`${path}/layers`) });
  const pawns = useQuery({ queryKey: pawnsKey, queryFn: () => api<Pawn[]>(`${path}/pawns`) });

  const saveWalls = useMutation({
    scope,
    mutationFn: (walls: MapEdge[]) => api<GameMap>(path, { method: "PATCH", body: { walls } }),
    onError: refresh,
  });
  const write = useMutation({
    scope,
    mutationFn: (request: { method: "POST" | "PATCH" | "DELETE"; url: string; body?: unknown }) =>
      api<unknown>(`${path}/${request.url}`, request),
    onSettled: () =>
      Promise.all([layersKey, pawnsKey].map((queryKey) => client.invalidateQueries({ queryKey }))),
  });

  return {
    map,
    layers,
    pawns,
    error: saveWalls.error ?? write.error,
    setWalls(change: (walls: MapEdge[]) => MapEdge[]) {
      const current = client.getQueryData<GameMap>(key);
      if (!current) return;
      const walls = change(current.walls);
      client.setQueryData<GameMap>(key, { ...current, walls });
      saveWalls.mutate(walls);
    },
    addLayer: (name: string) => write.mutate({ method: "POST", url: "layers", body: { name } }),
    updateLayer: (id: string, body: Partial<Omit<Layer, "id">>) =>
      write.mutate({ method: "PATCH", url: `layers/${id}`, body }),
    deleteLayer: (id: string) => write.mutate({ method: "DELETE", url: `layers/${id}` }),
    addPawn: (body: Partial<Pawn>) => write.mutate({ method: "POST", url: "pawns", body }),
    updatePawn(id: string, body: Partial<Omit<Pawn, "id">>) {
      client.setQueryData<Pawn[]>(pawnsKey, (list) => list?.map((p) => (p.id === id ? { ...p, ...body } : p)));
      write.mutate({ method: "PATCH", url: `pawns/${id}`, body });
    },
    deletePawn: (id: string) => write.mutate({ method: "DELETE", url: `pawns/${id}` }),
  };
}
