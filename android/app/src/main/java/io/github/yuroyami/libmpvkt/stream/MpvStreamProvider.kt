package io.github.yuroyami.libmpvkt.stream // 声明包名

interface MpvStreamProvider { // 定义接口 MpvStreamProvider
    fun open(uri: String): MpvStream? // 定义函数 open
} // 结束代码块

interface MpvStream { // 定义接口 MpvStream
    val isSeekable: Boolean // 声明只读变量 isSeekable

    fun read(into: java.nio.ByteBuffer): Int // 定义函数 read

    fun seek(offset: Long): Long // 定义函数 seek

    fun size(): Long // 定义函数 size

    fun close() // 定义函数 close

    fun cancel() {} // 定义函数 cancel
} // 结束代码块
