-- A map has at most one fog of war layer: it stores the revealed cells.
CREATE UNIQUE INDEX map_layers_one_fog_per_map ON map_layers(map_id) WHERE layer_type = 'fog';
