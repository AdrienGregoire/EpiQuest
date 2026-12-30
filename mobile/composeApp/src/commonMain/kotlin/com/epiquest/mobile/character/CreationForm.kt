/*
** EPITECH PROJECT, 2026
** CreationForm.kt
** File description:
** immutable state of the creation form
*/

package com.ironandspell.mobile.character

import com.ironandspell.mobile.api.*

val ABILITIES = listOf("str", "dex", "con", "int", "wis", "cha")
val CASTING_ABILITIES = listOf("int", "wis", "cha")
val STANDARD_ARRAY = listOf(15, 14, 13, 12, 10, 8)
const val POINT_BUY_BUDGET = 27
const val MAGIC_INITIATE = "magic-initiate"

private val POINT_COSTS = mapOf(8 to 0, 9 to 1, 10 to 2, 11 to 3, 12 to 4, 13 to 5, 14 to 7, 15 to 9)

data class MagicPick(
    val className: String? = null,
    val ability: String? = null,
    val cantrips: List<String> = emptyList(),
    val spell: String? = null,
)

data class CreationForm(
    val name: String = "",
    val speciesId: String? = null,
    val classId: String? = null,
    val backgroundId: String? = null,
    val pointBuy: Boolean = false,
    val scores: List<Int> = STANDARD_ARRAY,
    val threeOnes: Boolean = false,
    val plusTwo: String? = null,
    val plusOne: String? = null,
    val skills: List<String> = emptyList(),
    val equipment: String? = null,
    val cantrips: List<String> = emptyList(),
    val spells: List<String> = emptyList(),
    val spellbook: List<String> = emptyList(),
    val size: String? = null,
    val species: SpeciesChoices = SpeciesChoices(),
    val classChoices: ClassChoices = ClassChoices(),
    val magic: List<MagicPick> = listOf(MagicPick(), MagicPick()),
) {
    fun withSpecies(id: String) = copy(speciesId = id, size = null, species = SpeciesChoices())

    fun withClass(id: String) = copy(
        classId = id, skills = emptyList(), equipment = null, cantrips = emptyList(),
        spells = emptyList(), spellbook = emptyList(), classChoices = ClassChoices(),
    )

    fun withBackground(id: String) =
        copy(backgroundId = id, plusTwo = null, plusOne = null, magic = listOf(MagicPick(), MagicPick()))

    fun withMethod(buy: Boolean) = copy(pointBuy = buy, scores = if (buy) List(6) { 8 } else STANDARD_ARRAY)

    fun swapScore(index: Int, value: Int): CreationForm {
        val other = scores.indexOf(value)
        if (other < 0) return this
        return copy(scores = scores.toMutableList().also { it[other] = scores[index]; it[index] = value })
    }

    fun buyScore(index: Int, delta: Int): CreationForm {
        val value = scores[index] + delta
        if (value !in POINT_COSTS) return this
        val next = copy(scores = scores.toMutableList().also { it[index] = value })
        return if (next.pointsSpent() > POINT_BUY_BUDGET) this else next
    }

    fun pointsSpent(): Int = scores.sumOf { POINT_COSTS[it] ?: 0 }

    fun proficiencies(background: BackgroundDef?): List<String> =
        (background?.skills.orEmpty() + skills + species.skilled +
            listOfNotNull(species.keen_senses, species.skillful)).distinct()

    fun magicSlots(background: BackgroundDef?): List<String?> = buildList {
        background?.magic_initiate_class?.let { add(it) }
        if (species.versatile_feat == MAGIC_INITIATE) add(null)
    }

    fun toDraft(background: BackgroundDef?): CreationDraft? {
        val picks = magicSlots(background).mapIndexed { i, fixed ->
            val pick = magic[i]
            MagicInitiate(fixed ?: pick.className.orEmpty(), pick.ability ?: "int", pick.cantrips, pick.spell.orEmpty())
        }
        val (str, dex, con, int, wis) = scores
        return CreationDraft(
            name = name,
            species_id = speciesId ?: return null,
            class_id = classId ?: return null,
            background_id = backgroundId ?: return null,
            method = if (pointBuy) "point_buy" else "standard_array",
            scores = AbilityScores(str, dex, con, int, wis, scores[5]),
            bonuses = if (threeOnes) Bonuses("three_ones") else Bonuses("two_and_one", plusTwo ?: "str", plusOne ?: "str"),
            skills = skills,
            equipment = equipment?.let { Equipment("package", it) } ?: Equipment("gold"),
            cantrips = cantrips,
            spells = spells,
            choices = LevelOneChoices(size, species, classChoices, spellbook, picks),
        )
    }
}
