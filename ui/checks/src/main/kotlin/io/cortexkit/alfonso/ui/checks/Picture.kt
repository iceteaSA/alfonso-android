package io.cortexkit.alfonso.ui.checks

import java.awt.image.BufferedImage
import java.io.File
import javax.imageio.ImageIO
import kotlin.math.abs

/** A picture in the memory, one number for each pixel. */
internal class Picture(val width: Int, val height: Int, val pixels: IntArray) {
    /** Smaller by a whole number. Each new pixel is the average of the ones it stands for. */
    fun smaller(by: Int): Picture {
        val w = width / by
        val h = height / by
        val small = IntArray(w * h)
        for (y in 0 until h) for (x in 0 until w) {
            var red = 0
            var green = 0
            var blue = 0
            for (dy in 0 until by) for (dx in 0 until by) {
                val pixel = pixels[(y * by + dy) * width + x * by + dx]
                red += pixel shr 16 and 255
                green += pixel shr 8 and 255
                blue += pixel and 255
            }
            val count = by * by
            fun part(sum: Int) = (sum + count / 2) / count
            small[y * w + x] = 255 shl 24 or (part(red) shl 16) or (part(green) shl 8) or part(blue)
        }
        return Picture(w, h, small)
    }

    /** Null when both look the same, and otherwise the three beside each other: this one, the new one, and in red where they differ. */
    fun besides(new: Picture): Picture? {
        if (width == new.width && height == new.height && pixels.indices.all { isNear(pixels[it], new.pixels[it]) }) return null
        val w = maxOf(width, new.width)
        val h = maxOf(height, new.height)
        val all = IntArray((3 * w + 2 * GAP) * h) { WHITE }
        val row = 3 * w + 2 * GAP
        for (y in 0 until h) for (x in 0 until w) {
            val before = at(x, y)
            val now = new.at(x, y)
            all[y * row + x] = before
            all[y * row + w + GAP + x] = now
            all[y * row + 2 * (w + GAP) + x] = if (isNear(before, now)) now and 0xfefefe shr 1 or (0xff shl 24) or 0x7f7f7f else RED
        }
        return Picture(row, h, all)
    }

    private fun at(x: Int, y: Int) = if (x < width && y < height) pixels[y * width + x] else WHITE

    fun write(file: File) {
        file.absoluteFile.parentFile?.mkdirs()
        val image = BufferedImage(width, height, BufferedImage.TYPE_INT_RGB)
        image.setRGB(0, 0, width, height, pixels, 0, width)
        ImageIO.write(image, "png", file)
    }

    companion object {
        private const val GAP = 16
        private const val WHITE = -1
        private const val RED = 0xffff0000.toInt()

        /** Rounding alone can change a color by this much when Android's way of drawing gets a new version. Nobody sees it. */
        private const val ROOM = 6

        private fun isNear(a: Int, b: Int) =
            abs((a shr 16 and 255) - (b shr 16 and 255)) <= ROOM && abs((a shr 8 and 255) - (b shr 8 and 255)) <= ROOM &&
                abs((a and 255) - (b and 255)) <= ROOM

        fun beside(all: List<Picture>): Picture {
            val width = all.sumOf { it.width } + (all.size - 1) * GAP
            val height = all.maxOf { it.height }
            val whole = IntArray(width * height) { WHITE }
            var from = 0
            for (one in all) {
                for (y in 0 until one.height) one.pixels.copyInto(whole, y * width + from, y * one.width, (y + 1) * one.width)
                from += one.width + GAP
            }
            return Picture(width, height, whole)
        }

        fun read(file: File): Picture {
            val image = ImageIO.read(file)
            return Picture(image.width, image.height, image.getRGB(0, 0, image.width, image.height, null, 0, image.width))
        }
    }
}
