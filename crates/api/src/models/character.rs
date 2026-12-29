/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** character database loader for PDF export
 */

use rules::{
    Ability,
    creation::{Character, modifier},
    life::{CharacterState, HealthStatus, Limits},
    stats::{Currency, DerivedStats},
};
use serde::Deserialize;
use serde_json::Value;
use sqlx::{FromRow, PgPool, types::Json};
use uuid::Uuid;

use crate::pdf::view_model::{
    AbilityEntry, CharacterSheetView, CurrencyView, InventoryEntry, NoteEntry, SheetDisplayLabels,
    SpellEntry, SpellcastingView, ability_code, health_status_label,
};

#[derive(Debug, Clone, FromRow)]
pub struct CharacterRow {
    pub id: Uuid,
    pub campaign_id: Uuid,
    pub owner_id: Uuid,
    pub name: String,
    pub class_name: String,
    pub class_hit_die: i16,
    pub species_name: String,
    pub species_speed: i32,
    pub level: i16,
    pub hp_current: i32,
    pub hp_max: i32,
    pub armor_class: i32,
    pub data: Json<Value>,
}

#[derive(Debug, Clone, FromRow)]
pub struct CharacterSpellRow {
    pub name: String,
    pub level: i16,
    pub school: String,
    pub casting_time: String,
    pub range: String,
    pub duration: String,
    pub prepared: bool,
}

#[derive(Debug, Clone, FromRow)]
pub struct CharacterItemRow {
    pub name: String,
    pub quantity: i32,
    pub data: Json<Value>,
}

#[derive(Debug, Default, Deserialize)]
struct ExtraAbilityScores {
    #[serde(alias = "str")]
    strength: Option<u8>,
    #[serde(alias = "dex")]
    dexterity: Option<u8>,
    #[serde(alias = "con")]
    constitution: Option<u8>,
    #[serde(alias = "int")]
    intelligence: Option<u8>,
    #[serde(alias = "wis")]
    wisdom: Option<u8>,
    #[serde(alias = "cha")]
    charisma: Option<u8>,
}

impl ExtraAbilityScores {
    fn get(&self, ability: Ability) -> Option<u8> {
        match ability {
            Ability::Str => self.strength,
            Ability::Dex => self.dexterity,
            Ability::Con => self.constitution,
            Ability::Int => self.intelligence,
            Ability::Wis => self.wisdom,
            Ability::Cha => self.charisma,
        }
    }
}

#[derive(Debug, Default, Deserialize)]
struct ExtraCharacterData {
    background_name: Option<String>,
    subclass_name: Option<String>,
    ability_scores: Option<ExtraAbilityScores>,
    #[serde(default)]
    saving_throws: Vec<String>,
    #[serde(default)]
    skills: Vec<String>,
    #[serde(default)]
    feats: Vec<String>,
    #[serde(default)]
    warnings: Vec<String>,
    #[serde(default)]
    notes: Vec<NoteEntry>,
    #[serde(default)]
    inventory: Vec<InventoryEntry>,
    currency: Option<Currency>,
    spellcasting: Option<SpellcastingView>,
    proficiency_bonus: Option<i32>,
    speed_ft: Option<i32>,
    #[serde(default)]
    speed_penalty_ft: i32,
    #[serde(default)]
    stealth_disadvantage: bool,
    #[serde(default)]
    temporary_hit_points: i32,
    #[serde(default)]
    hit_dice_spent: u8,
    #[serde(default)]
    dead: bool,
    character: Option<Character>,
    derived_stats: Option<DerivedStats>,
    state: Option<CharacterState>,
}

impl CharacterRow {
    pub async fn find_in_campaign(
        pool: &PgPool,
        campaign_id: Uuid,
        character_id: Uuid,
    ) -> Result<Option<Self>, sqlx::Error> {
        sqlx::query_as::<_, Self>(
            r#"
            SELECT c.id,
                   c.campaign_id,
                   c.owner_id,
                   c.name,
                   cl.name AS class_name,
                   cl.hit_die AS class_hit_die,
                   sp.name AS species_name,
                   sp.speed AS species_speed,
                   c.level,
                   c.hp_current,
                   c.hp_max,
                   c.armor_class,
                   c.data
            FROM characters c
            JOIN classes cl ON cl.id = c.class_id
            JOIN species sp ON sp.id = c.species_id
            WHERE c.id = $1 AND c.campaign_id = $2
            "#,
        )
        .bind(character_id)
        .bind(campaign_id)
        .fetch_optional(pool)
        .await
    }

    pub async fn list_spells(
        pool: &PgPool,
        character_id: Uuid,
    ) -> Result<Vec<SpellEntry>, sqlx::Error> {
        let rows = sqlx::query_as::<_, CharacterSpellRow>(
            r#"
            SELECT s.name, s.level, s.school, s.casting_time, s.range, s.duration, cs.prepared
            FROM character_spells cs
            JOIN spells s ON s.id = cs.spell_id
            WHERE cs.character_id = $1
            ORDER BY s.level ASC, s.name ASC
            "#,
        )
        .bind(character_id)
        .fetch_all(pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|r| SpellEntry {
                name: r.name,
                level: u8::try_from(r.level.clamp(0, 9)).unwrap_or(0),
                school: r.school,
                casting_time: r.casting_time,
                range: r.range,
                duration: r.duration,
                prepared: r.prepared,
            })
            .collect())
    }

    pub async fn list_items(
        pool: &PgPool,
        character_id: Uuid,
    ) -> Result<Vec<InventoryEntry>, sqlx::Error> {
        let rows = sqlx::query_as::<_, CharacterItemRow>(
            r#"
            SELECT i.name, ci.quantity, i.data
            FROM character_items ci
            JOIN items i ON i.id = ci.item_id
            WHERE ci.character_id = $1
            ORDER BY i.name ASC
            "#,
        )
        .bind(character_id)
        .fetch_all(pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|r| {
                let weight_lb = r
                    .data
                    .0
                    .get("weight_lb")
                    .or_else(|| r.data.0.get("weight"))
                    .and_then(Value::as_f64)
                    .filter(|w| w.is_finite() && *w >= 0.0)
                    .unwrap_or(0.0);
                let equipped = r
                    .data
                    .0
                    .get("equipped")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);

                InventoryEntry {
                    name: r.name,
                    quantity: u32::try_from(r.quantity.max(0)).unwrap_or(0),
                    weight_lb,
                    equipped,
                }
            })
            .collect())
    }

    pub fn into_sheet_view(
        self,
        campaign_name: &str,
        spells: Vec<SpellEntry>,
        rel_items: Vec<InventoryEntry>,
    ) -> CharacterSheetView {
        let extra: ExtraCharacterData = serde_json::from_value(self.data.0).unwrap_or_default();
        let level = u8::try_from(self.level.clamp(1, 20)).unwrap_or(1);
        let hit_die = u8::try_from(self.class_hit_die.clamp(1, 20)).unwrap_or(8);

        if let (Some(character), Some(derived), Some(state)) =
            (&extra.character, &extra.derived_stats, &extra.state)
        {
            let spell_slots = derived
                .spellcasting
                .as_ref()
                .map(|s| s.slots.as_slice())
                .unwrap_or(&[]);
            let limits = Limits::for_character(character, hit_die, spell_slots, false);

            return CharacterSheetView::from_rules(
                character,
                derived,
                state,
                &limits,
                SheetDisplayLabels {
                    campaign_name: Some(campaign_name),
                    class_name: &self.class_name,
                    subclass_name: extra.subclass_name.as_deref(),
                    species_name: &self.species_name,
                    background_name: extra.background_name.as_deref(),
                },
                spells,
            );
        }

        let proficiency_bonus = extra
            .proficiency_bonus
            .unwrap_or_else(|| 2 + i32::from((level - 1) / 4));
        let proficient_saves: Vec<Ability> = extra
            .saving_throws
            .iter()
            .filter_map(|s| Ability::from_name(s))
            .collect();

        let abilities: Vec<AbilityEntry> = Ability::ALL
            .into_iter()
            .map(|ability| {
                let score = extra
                    .ability_scores
                    .as_ref()
                    .and_then(|s| s.get(ability))
                    .unwrap_or(10);
                let mod_val = i32::from(modifier(score));
                let is_prof = proficient_saves.contains(&ability);

                AbilityEntry {
                    code: ability_code(ability).to_string(),
                    name: ability.name().to_string(),
                    score,
                    modifier: mod_val,
                    saving_throw: if is_prof {
                        mod_val + proficiency_bonus
                    } else {
                        mod_val
                    },
                    saving_throw_proficient: is_prof,
                }
            })
            .collect();

        let initiative = abilities
            .iter()
            .find(|a| a.code == "DEX")
            .map(|a| a.modifier)
            .unwrap_or(0);
        let str_score = abilities
            .iter()
            .find(|a| a.code == "STR")
            .map(|a| a.score)
            .unwrap_or(10);

        let inventory = if rel_items.is_empty() {
            extra.inventory
        } else {
            rel_items
        };
        let currency: CurrencyView = extra.currency.unwrap_or_default().into();
        let coin_weight = f64::from(
            currency
                .cp
                .saturating_add(currency.sp)
                .saturating_add(currency.ep)
                .saturating_add(currency.gp)
                .saturating_add(currency.pp),
        ) / 50.0;
        let carried_weight_lb = inventory
            .iter()
            .map(|item| item.weight_lb * f64::from(item.quantity))
            .sum::<f64>()
            + coin_weight;
        let capacity = f64::from(str_score) * 15.0;
        let over_capacity = carried_weight_lb > capacity;

        let health_status = if extra.dead {
            HealthStatus::Dead
        } else if self.hp_current <= 0 {
            HealthStatus::Unconscious
        } else if self.hp_current >= self.hp_max {
            HealthStatus::Unharmed
        } else if self.hp_current * 2 <= self.hp_max {
            HealthStatus::Bloodied
        } else {
            HealthStatus::Wounded
        };

        CharacterSheetView {
            name: self.name,
            campaign_name: Some(campaign_name.to_string()),
            class_name: self.class_name,
            subclass_name: extra.subclass_name,
            species_name: self.species_name,
            background_name: extra.background_name,
            level,
            proficiency_bonus,
            armor_class: self.armor_class,
            initiative,
            speed_ft: extra.speed_ft.unwrap_or(self.species_speed),
            speed_penalty_ft: extra.speed_penalty_ft,
            stealth_disadvantage: extra.stealth_disadvantage,
            hp_current: self.hp_current,
            hp_max: self.hp_max,
            hp_temp: extra.temporary_hit_points,
            hit_die,
            hit_dice_available: level.saturating_sub(extra.hit_dice_spent),
            health_status: health_status_label(health_status).to_string(),
            abilities,
            skills: extra.skills,
            warnings: extra.warnings,
            feats: extra.feats,
            spellcasting: extra.spellcasting,
            spells,
            inventory,
            carried_weight_lb,
            carrying_capacity_lb: Some(capacity),
            push_drag_lift_lb: Some(f64::from(str_score) * 30.0),
            over_capacity,
            currency,
            notes: extra.notes,
        }
    }
}
