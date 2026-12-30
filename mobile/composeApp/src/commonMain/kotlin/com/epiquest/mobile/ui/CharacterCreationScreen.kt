/*
** EPITECH PROJECT, 2026
** CharacterCreationScreen.kt
** File description:
** character creation form
*/

package com.ironandspell.mobile.ui

import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.ironandspell.mobile.api.CharacterOptions
import com.ironandspell.mobile.api.CreationDraft
import com.ironandspell.mobile.character.*
import kotlinx.serialization.json.jsonPrimitive

@Composable
fun CharacterCreationScreen(
    options: CharacterOptions,
    isSubmitting: Boolean,
    errorMessage: String?,
    onSubmit: (CreationDraft) -> Unit,
    onBack: () -> Unit,
) {
    var form by remember { mutableStateOf(CreationForm()) }
    val data = options.data
    val species = data.species.find { it.id == form.speciesId }
    val clazz = data.classes.find { it.id == form.classId }
    val background = data.backgrounds.find { it.id == form.backgroundId }
    val spellNames = remember(options) { options.spells.associate { it.slug to it.name } }
    val spellName = { slug: String -> spellNames[slug] ?: label(slug) }
    val featName = { id: String -> data.feats.find { it.id == id }?.name ?: label(id) }

    Column(
        modifier = Modifier.fillMaxSize().safeDrawingPadding().verticalScroll(rememberScrollState()).padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        TextButton(onClick = onBack) { Text("Back") }
        Text("New character", style = MaterialTheme.typography.headlineMedium)
        OutlinedTextField(
            value = form.name,
            onValueChange = { form = form.copy(name = it.take(100)) },
            label = { Text("Name") },
            singleLine = true,
            modifier = Modifier.fillMaxWidth(),
        )
        Pick("Species", data.species.map { it.id }, form.speciesId) { form = form.withSpecies(it) }
        Pick("Class", data.classes.map { it.id }, form.classId) { form = form.withClass(it) }
        Pick("Background", data.backgrounds.map { it.id }, form.backgroundId) { form = form.withBackground(it) }

        Text("Abilities", style = MaterialTheme.typography.titleLarge)
        Pick("Method", listOf("standard-array", "point-buy"), if (form.pointBuy) "point-buy" else "standard-array") {
            val buy = it == "point-buy"
            if (buy != form.pointBuy) form = form.withMethod(buy)
        }
        if (form.pointBuy) Text("Points: ${form.pointsSpent()} / $POINT_BUY_BUDGET")
        ABILITIES.forEachIndexed { i, ability ->
            if (form.pointBuy) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Text("${ability.uppercase()}: ${form.scores[i]}", Modifier.weight(1f))
                    TextButton(onClick = { form = form.buyScore(i, -1) }) { Text("−") }
                    TextButton(onClick = { form = form.buyScore(i, 1) }) { Text("+") }
                }
            } else {
                Pick(ability.uppercase(), STANDARD_ARRAY.map { it.toString() }, form.scores[i].toString()) {
                    form = form.swapScore(i, it.toInt())
                }
            }
        }

        if (background != null) {
            val bonus = background.ability_options
            Pick("Ability bonuses", listOf("+2/+1", "+1/+1/+1"), if (form.threeOnes) "+1/+1/+1" else "+2/+1") {
                form = form.copy(threeOnes = it == "+1/+1/+1")
            }
            if (!form.threeOnes) {
                Pick("+2", bonus, form.plusTwo) { form = form.copy(plusTwo = it) }
                Pick("+1", bonus - listOfNotNull(form.plusTwo).toSet(), form.plusOne) { form = form.copy(plusOne = it) }
            }
        }

        if (species != null) {
            val traits = species.traits
            val choices = form.species
            if (species.sizes.size > 1) Pick("Size", species.sizes, form.size) { form = form.copy(size = it) }
            Pick("Draconic ancestry", traits.draconic_ancestry, choices.draconic_ancestry) {
                form = form.copy(species = choices.copy(draconic_ancestry = it))
            }
            Pick("Lineage", traits.lineage, choices.lineage) { form = form.copy(species = choices.copy(lineage = it)) }
            if (traits.lineage_has_ability) {
                Pick("Lineage spellcasting ability", CASTING_ABILITIES, choices.lineage_ability) {
                    form = form.copy(species = choices.copy(lineage_ability = it))
                }
            }
            Pick("Giant ancestry", traits.giant_ancestry, choices.giant_ancestry) {
                form = form.copy(species = choices.copy(giant_ancestry = it))
            }
            Pick("Fiendish legacy", traits.fiendish_legacy, choices.fiendish_legacy) {
                form = form.copy(species = choices.copy(fiendish_legacy = it))
            }
            Pick("Keen senses", traits.keen_senses, choices.keen_senses) {
                form = form.copy(species = choices.copy(keen_senses = it))
            }
            if (traits.skillful) {
                Pick("Skillful", options.skills, choices.skillful) {
                    form = form.copy(species = choices.copy(skillful = it))
                }
            }
            if (traits.versatile) {
                val feats = data.feats.filter { it.is_origin && (it.repeatable || it.id != background?.origin_feat) }
                Pick("Versatile feat", feats.map { it.id }, choices.versatile_feat, featName) {
                    form = form.copy(species = choices.copy(versatile_feat = it, skilled = emptyList()))
                }
            }
            if (choices.versatile_feat == "skilled") {
                Chips("Skilled", options.skills, choices.skilled, max = 3) {
                    form = form.copy(species = choices.copy(skilled = it))
                }
            }
        }

        if (clazz != null) {
            val choices = form.classChoices
            Chips("Skills", clazz.skill_choices - background?.skills.orEmpty().toSet(), form.skills, max = clazz.skill_count) {
                form = form.copy(skills = it, classChoices = choices.copy(expertise = emptyList()))
            }
            val gold = "${clazz.starting_gold} gold"
            val packages = clazz.equipment_packages.map { it[0].jsonPrimitive.content }
            Pick("Equipment", packages + gold, form.equipment ?: gold) {
                form = form.copy(equipment = it.takeIf { pick -> pick != gold })
            }
            clazz.weapon_mastery?.let { mastery ->
                val weapons = data.items.filter { it.weapon_melee != null && (!mastery.melee_only || it.weapon_melee) }
                Chips("Weapon masteries", weapons.map { it.id }, choices.weapon_masteries, max = mastery.count) {
                    form = form.copy(classChoices = choices.copy(weapon_masteries = it))
                }
            }
            if (clazz.fighting_style) {
                Pick("Fighting style", data.feats.filter { it.is_fighting_style }.map { it.id }, choices.fighting_style, featName) {
                    form = form.copy(classChoices = choices.copy(fighting_style = it))
                }
            }
            clazz.expertise_count?.let { n ->
                Chips("Expertise", form.proficiencies(background), choices.expertise, max = n) {
                    form = form.copy(classChoices = choices.copy(expertise = it))
                }
            }
            Pick("Divine order", clazz.divine_order, choices.divine_order) {
                form = form.copy(classChoices = choices.copy(divine_order = it))
            }
            Pick("Primal order", clazz.primal_order, choices.primal_order) {
                form = form.copy(classChoices = choices.copy(primal_order = it))
            }
            Pick("Eldritch invocation", clazz.eldritch_invocations, choices.eldritch_invocation) {
                form = form.copy(classChoices = choices.copy(eldritch_invocation = it))
            }
            clazz.spellcasting?.let { magic ->
                if (magic.cantrips_known > 0) {
                    Chips("Cantrips", magic.cantrip_list, form.cantrips, spellName, magic.cantrips_known) {
                        form = form.copy(cantrips = it)
                    }
                }
                magic.grimoire_size?.let { size ->
                    Chips("Spellbook", magic.spell_list, form.spellbook, spellName, size) {
                        form = form.copy(spellbook = it, spells = form.spells.filter { spell -> spell in it })
                    }
                }
                if (magic.spells_prepared > 0) {
                    val from = if (magic.grimoire_size != null) form.spellbook else magic.spell_list
                    Chips("Prepared spells", from, form.spells, spellName, magic.spells_prepared) {
                        form = form.copy(spells = it)
                    }
                }
            }
        }

        form.magicSlots(background).forEachIndexed { i, fixed ->
            val pick = form.magic[i]
            val update = { next: MagicPick ->
                form = form.copy(magic = form.magic.toMutableList().also { it[i] = next })
            }
            val className = fixed ?: pick.className
            Text("Magic Initiate", style = MaterialTheme.typography.titleLarge)
            if (fixed == null) {
                val lists = listOf("cleric", "druid", "wizard") - listOfNotNull(background?.magic_initiate_class).toSet()
                Pick("Spell list", lists, pick.className) { update(MagicPick(className = it, ability = pick.ability)) }
            }
            Pick("Spellcasting ability", CASTING_ABILITIES, pick.ability) { update(pick.copy(ability = it)) }
            data.classes.find { it.id == className }?.spellcasting?.let { magic ->
                Chips("Cantrips", magic.cantrip_list, pick.cantrips, spellName, 2) { update(pick.copy(cantrips = it)) }
                Pick("Level 1 spell", magic.spell_list, pick.spell, spellName) { update(pick.copy(spell = it)) }
            }
        }

        errorMessage?.let { Text(it, color = MaterialTheme.colorScheme.error) }
        val draft = form.toDraft(background)
        Button(
            onClick = { draft?.let(onSubmit) },
            enabled = draft != null && form.name.isNotBlank() && !isSubmitting,
            modifier = Modifier.fillMaxWidth(),
        ) {
            Text("Create character")
        }
    }
}
