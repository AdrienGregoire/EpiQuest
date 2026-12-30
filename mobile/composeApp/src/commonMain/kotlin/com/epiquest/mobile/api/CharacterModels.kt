/*
** EPITECH PROJECT, 2026
** CharacterModels.kt
** File description:
** character creation DTOs
*/

package com.ironandspell.mobile.api

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonArray

@Serializable
data class CampaignDto(val id: String, val name: String)

@Serializable
data class CharacterSummary(
    val id: String,
    val name: String,
    val class_name: String,
    val species_name: String,
    val level: Int,
    val max_hp: Int,
    val armor_class: Int,
)

@Serializable
data class CharacterOptions(val data: RulesData, val skills: List<String>, val spells: List<Named>)

@Serializable
data class Named(val slug: String, val name: String)

@Serializable
data class RulesData(
    val species: List<SpeciesDef>,
    val classes: List<ClassDef>,
    val backgrounds: List<BackgroundDef>,
    val feats: List<FeatDef>,
    val items: List<ItemDef>,
)

@Serializable
data class SpeciesDef(val id: String, val name: String, val sizes: List<String>, val traits: SpeciesTraits)

@Serializable
data class SpeciesTraits(
    val draconic_ancestry: List<String>? = null,
    val lineage: List<String>? = null,
    val lineage_has_ability: Boolean = false,
    val giant_ancestry: List<String>? = null,
    val fiendish_legacy: List<String>? = null,
    val keen_senses: List<String>? = null,
    val skillful: Boolean = false,
    val versatile: Boolean = false,
)

@Serializable
data class ClassDef(
    val id: String,
    val name: String,
    val skill_choices: List<String>,
    val skill_count: Int,
    val equipment_packages: List<JsonArray>,
    val starting_gold: Int,
    val spellcasting: SpellcastingDef? = null,
    val weapon_mastery: WeaponMastery? = null,
    val fighting_style: Boolean = false,
    val expertise_count: Int? = null,
    val divine_order: List<String>? = null,
    val primal_order: List<String>? = null,
    val eldritch_invocations: List<String>? = null,
)

@Serializable
data class SpellcastingDef(
    val cantrips_known: Int,
    val spells_prepared: Int,
    val cantrip_list: List<String>,
    val spell_list: List<String>,
    val grimoire_size: Int? = null,
)

@Serializable
data class WeaponMastery(val count: Int, val melee_only: Boolean)

@Serializable
data class BackgroundDef(
    val id: String,
    val name: String,
    val skills: List<String>,
    val ability_options: List<String>,
    val magic_initiate_class: String? = null,
    val origin_feat: String? = null,
)

@Serializable
data class FeatDef(
    val id: String,
    val name: String,
    val is_origin: Boolean,
    val is_fighting_style: Boolean,
    val repeatable: Boolean = false,
)

@Serializable
data class ItemDef(val id: String, val name: String, val weapon_melee: Boolean? = null)

@Serializable
data class AbilityScores(
    val strength: Int,
    val dexterity: Int,
    val constitution: Int,
    val intelligence: Int,
    val wisdom: Int,
    val charisma: Int,
)

@Serializable
data class Bonuses(val kind: String, val plus_two: String? = null, val plus_one: String? = null)

@Serializable
data class Equipment(val kind: String, val id: String? = null)

@Serializable
data class SpeciesChoices(
    val draconic_ancestry: String? = null,
    val lineage: String? = null,
    val lineage_ability: String? = null,
    val giant_ancestry: String? = null,
    val fiendish_legacy: String? = null,
    val keen_senses: String? = null,
    val skillful: String? = null,
    val versatile_feat: String? = null,
    val skilled: List<String> = emptyList(),
)

@Serializable
data class ClassChoices(
    val weapon_masteries: List<String> = emptyList(),
    val fighting_style: String? = null,
    val expertise: List<String> = emptyList(),
    val divine_order: String? = null,
    val primal_order: String? = null,
    val eldritch_invocation: String? = null,
)

@Serializable
data class MagicInitiate(
    @SerialName("class") val className: String,
    val ability: String,
    val cantrips: List<String>,
    val spell: String,
)

@Serializable
data class LevelOneChoices(
    val size: String? = null,
    val species: SpeciesChoices = SpeciesChoices(),
    val `class`: ClassChoices = ClassChoices(),
    val spellbook: List<String> = emptyList(),
    val magic_initiate: List<MagicInitiate> = emptyList(),
)

@Serializable
data class CreationDraft(
    val name: String,
    val species_id: String,
    val class_id: String,
    val background_id: String,
    val method: String,
    val scores: AbilityScores,
    val bonuses: Bonuses,
    val skills: List<String>,
    val equipment: Equipment,
    val cantrips: List<String>,
    val spells: List<String>,
    val choices: LevelOneChoices,
)
