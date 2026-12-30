/*
** EPITECH PROJECT, 2026
** CreationFormTest.kt
** File description:
** creation form tests
*/

package com.ironandspell.mobile

import com.ironandspell.mobile.character.CreationForm
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull

class CreationFormTest {
    @Test
    fun swappingKeepsTheStandardArray() {
        assertEquals(listOf(8, 14, 13, 12, 10, 15), CreationForm().swapScore(0, 8).scores)
    }

    @Test
    fun pointBuyNeverExceedsTheBudget() {
        var form = CreationForm().withMethod(true)
        repeat(6) { index -> repeat(7) { form = form.buyScore(index, 1) } }

        assertEquals(27, form.pointsSpent())
    }

    @Test
    fun noDraftWhileMainPicksAreMissing() {
        assertNull(CreationForm(name = "Lyra").toDraft(null))
    }

    @Test
    fun changingClassDropsItsChoices() {
        val form = CreationForm(skills = listOf("arcana"), spells = listOf("shield")).withClass("fighter")

        assertEquals(emptyList(), form.skills)
        assertEquals(emptyList(), form.spells)
    }
}
