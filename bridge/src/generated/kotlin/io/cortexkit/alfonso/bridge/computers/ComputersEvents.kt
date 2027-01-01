// Made by rust/phone-mirror from rust/phone-computers/src/events.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.computers

import io.cortexkit.alfonso.bridge.ComputerKey

/** One of the four pages. */
sealed interface At {
    /** The list of the computers. */
    data object List : At

    /** The page of one computer. */
    data class Computer(val computer: ComputerKey) : At

    /** The page with the parts of one computer. */
    data class Parts(val computer: ComputerKey) : At

    /** The page with the updates. */
    data object Updates : At
}
