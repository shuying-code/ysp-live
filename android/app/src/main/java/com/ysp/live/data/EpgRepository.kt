package com.ysp.live.data // 声明包名

import android.util.Log // 引入依赖 android.util.Log
import com.ysp.live.NativeCore // 引入依赖 com.ysp.live.NativeCore
import org.json.JSONArray // 引入依赖 org.json.JSONArray
import java.io.ByteArrayOutputStream // 引入依赖 java.io.ByteArrayOutputStream
import java.net.HttpURLConnection // 引入依赖 java.net.HttpURLConnection
import java.net.URL // 引入依赖 java.net.URL
import java.text.SimpleDateFormat // 引入依赖 java.text.SimpleDateFormat
import java.util.Locale // 引入依赖 java.util.Locale
import java.util.TimeZone // 引入依赖 java.util.TimeZone
import java.util.concurrent.ConcurrentHashMap // 引入依赖 java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.Executors // 引入依赖 java.util.concurrent.Executors

data class EpgProgram( // 定义类 EpgProgram
    val id: String, // 声明只读变量 id
    val title: String, // 声明只读变量 title
    val startTime: Long, // 声明只读变量 startTime
    val endTime: Long, // 声明只读变量 endTime
    val startLabel: String, // 声明只读变量 startLabel
    val endLabel: String, // 声明只读变量 endLabel
) // 结束代码块

object EpgRepository { // 定义单例对象 EpgRepository
    private const val TAG = "YspLive" // 声明只读变量 TAG
    private const val CONNECT_TIMEOUT_MS = 5_000 // 声明只读变量 CONNECT_TIMEOUT_MS
    private const val READ_TIMEOUT_MS = 8_000 // 声明只读变量 READ_TIMEOUT_MS
    private const val MAX_RESPONSE_BYTES = 2L * 1024 * 1024 // 声明只读变量 MAX_RESPONSE_BYTES
    private const val MAX_PROGRAMS = 2_048 // 声明只读变量 MAX_PROGRAMS
    private const val MAX_CACHE_ENTRIES = 48 // 声明只读变量 MAX_CACHE_ENTRIES
    private const val USER_AGENT = // 声明只读变量 USER_AGENT
        "Mozilla/5.0 (Linux; Android 12) AppleWebKit/537.36 " + // 执行语句
            "(KHTML, like Gecko) Chrome/131.0.0.0 Mobile Safari/537.36" // 执行语句

    private val executor = Executors.newSingleThreadExecutor { runnable -> // 声明只读变量 executor
        Thread(runnable, "ysp-epg").apply { isDaemon = true } // 赋值 Thread(runnable, "ysp...
    } // 结束代码块
    private val cache = ConcurrentHashMap<String, List<EpgProgram>>() // 声明只读变量 cache

    fun load( // 定义函数 load
        pid: String, // 执行语句
        date: String, // 执行语句
        callback: (Result<List<EpgProgram>>) -> Unit, // 执行语句
    ) { // 执行语句
        val cacheKey = "$pid/$date" // 声明只读变量 cacheKey
        cache[cacheKey]?.let { // 执行语句
            callback(Result.success(it)) // 调用 callback
            return // 返回结果
        } // 结束代码块
        executor.execute { // 执行语句
            val result = runCatching { fetch(pid, date) } // 声明只读变量 result
                .onFailure { error -> // 执行语句
                    Log.w(TAG, "节目单加载失败", error) // 执行语句
                } // 结束代码块
                .onSuccess { programs -> // 执行语句
                    if (cache.size >= MAX_CACHE_ENTRIES) cache.clear() // 条件判断
                    cache[cacheKey] = programs // 赋值 cache[cacheKey]
                } // 结束代码块
            callback(result) // 调用 callback
        } // 结束代码块
    } // 结束代码块

    private fun fetch(pid: String, date: String): List<EpgProgram> { // 定义函数 fetch
        if (pid.startsWith("gdtv-")) {
            return emptyList()
        }
        if (pid.startsWith("fengshows-")) {
            return fetchFengshows(pid.removePrefix("fengshows-"), date)
        }
        val endpoint = NativeCore.epgUrl(pid, date) // 声明只读变量 endpoint
            ?: error("节目单地址无效") // 执行语句
        val connection = URL(endpoint).openConnection() as HttpURLConnection // 声明只读变量 connection
        try { // 异常捕获块
            connection.requestMethod = "GET" // 赋值 connection.requestMethod
            connection.connectTimeout = CONNECT_TIMEOUT_MS // 赋值 connection.connectTim...
            connection.readTimeout = READ_TIMEOUT_MS // 赋值 connection.readTimeout
            connection.instanceFollowRedirects = true // 赋值 connection.instanceFo...
            connection.setRequestProperty("Referer", "https://yangshipin.cn/") // 执行语句
            connection.setRequestProperty("User-Agent", USER_AGENT) // 执行语句
            connection.setRequestProperty("Accept", "application/octet-stream") // 执行语句
            if (connection.responseCode !in 200..299) { // 条件判断
                error("节目单请求失败：HTTP ${connection.responseCode}") // 调用 error
            } // 结束代码块
            val declaredLength = connection.contentLength.toLong() // 声明只读变量 declaredLength
            if (declaredLength > MAX_RESPONSE_BYTES) { // 条件判断
                error("节目单响应过大") // 调用 error
            } // 结束代码块
            val body = connection.inputStream.use { input -> // 声明只读变量 body
                val output = ByteArrayOutputStream() // 声明只读变量 output
                val buffer = ByteArray(16 * 1024) // 声明只读变量 buffer
                var total = 0L // 声明可变变量 total
                while (true) { // 条件循环
                    val read = input.read(buffer) // 声明只读变量 read
                    if (read < 0) break // 条件判断
                    total += read // 执行语句
                    if (total > MAX_RESPONSE_BYTES) { // 条件判断
                        error("节目单响应过大") // 调用 error
                    } // 结束代码块
                    output.write(buffer, 0, read) // 执行语句
                } // 结束代码块
                output.toByteArray() // 执行语句
            } // 结束代码块
            return parsePrograms(body) // 返回结果
        } finally { // 最终清理逻辑
            connection.disconnect() // 执行语句
        } // 结束代码块
    } // 结束代码块

    private fun fetchFengshows(liveId: String, date: String): List<EpgProgram> {
        val validId = liveId.length in 8..64 && liveId.all { it.isDigit() || it in 'a'..'f' || it in 'A'..'F' || it == '-' }
        if (!validId) error("凤凰秀频道 ID 无效")
        val endpoint = "https://api.fengshows.cn/live/$liveId/resources?dir=asc&date=$date&page=1&page_size=99"
        val connection = URL(endpoint).openConnection() as HttpURLConnection
        try {
            connection.requestMethod = "GET"
            connection.connectTimeout = CONNECT_TIMEOUT_MS
            connection.readTimeout = READ_TIMEOUT_MS
            connection.instanceFollowRedirects = true
            connection.setRequestProperty("Referer", "https://www.fengshows.com/")
            connection.setRequestProperty("User-Agent", USER_AGENT)
            connection.setRequestProperty("Accept", "application/json")
            if (connection.responseCode !in 200..299) {
                error("凤凰秀节目单请求失败：HTTP ${connection.responseCode}")
            }
            val body = connection.inputStream.use { input ->
                val output = ByteArrayOutputStream()
                val buffer = ByteArray(16 * 1024)
                var total = 0L
                while (true) {
                    val read = input.read(buffer)
                    if (read < 0) break
                    total += read
                    if (total > MAX_RESPONSE_BYTES) error("节目单响应过大")
                    output.write(buffer, 0, read)
                }
                output.toString("UTF-8")
            }
            return parseFengshowsPrograms(body)
        } finally {
            connection.disconnect()
        }
    }

    private fun parseFengshowsPrograms(json: String): List<EpgProgram> {
        val array = JSONArray(json)
        val utcParser = SimpleDateFormat("yyyy-MM-dd'T'HH:mm:ss", Locale.US).apply {
            timeZone = TimeZone.getTimeZone("UTC")
        }
        val cstFormatter = SimpleDateFormat("HH:mm", Locale.US).apply {
            timeZone = TimeZone.getTimeZone("Asia/Shanghai")
        }
        val entries = ArrayList<Pair<Long, String>>()
        for (i in 0 until minOf(array.length(), MAX_PROGRAMS)) {
            val item = array.optJSONObject(i) ?: continue
            val title = item.optString("title").trim()
            val eventTime = item.optString("event_time").trim()
            if (title.isEmpty() || eventTime.length < 19) continue
            val parsed = runCatching { utcParser.parse(eventTime.substring(0, 19)) }.getOrNull() ?: continue
            entries += (parsed.time / 1000L) to title
        }
        entries.sortBy { it.first }
        return entries.mapIndexed { idx, (startSec, title) ->
            val endSec = entries.getOrNull(idx + 1)?.first?.coerceAtLeast(startSec + 60L)
                ?: (startSec + 3600L)
            EpgProgram(
                id = "$startSec-$title",
                title = title,
                startTime = startSec,
                endTime = endSec,
                startLabel = cstFormatter.format(java.util.Date(startSec * 1000L)),
                endLabel = cstFormatter.format(java.util.Date(endSec * 1000L)),
            )
        }
    }

    private fun parsePrograms(data: ByteArray): List<EpgProgram> { // 定义函数 parsePrograms
        val reader = ProtoReader(data) // 声明只读变量 reader
        val programs = ArrayList<EpgProgram>() // 声明只读变量 programs
        while (reader.hasMore() && programs.size < MAX_PROGRAMS) { // 条件循环
            val key = reader.readVarint() // 声明只读变量 key
            val tag = (key ushr 3).toInt() // 声明只读变量 tag
            val wire = (key and 0x7L).toInt() // 声明只读变量 wire
            if (tag == 2 && wire == 2) { // 条件判断
                parseProgram(reader.readBytes())?.let(programs::add) // 调用 parseProgram
            } else { // 否则分支
                reader.skip(wire) // 执行语句
            } // 结束代码块
        } // 结束代码块
        return programs.sortedBy(EpgProgram::startTime) // 返回结果
    } // 结束代码块

    private fun parseProgram(data: ByteArray): EpgProgram? { // 定义函数 parseProgram
        val reader = ProtoReader(data) // 声明只读变量 reader
        var id = "" // 声明可变变量 id
        var title = "" // 声明可变变量 title
        var startTime = 0L // 声明可变变量 startTime
        var endTime = 0L // 声明可变变量 endTime
        var startLabel = "" // 声明可变变量 startLabel
        var endLabel = "" // 声明可变变量 endLabel

        while (reader.hasMore()) { // 条件循环
            val key = reader.readVarint() // 声明只读变量 key
            val tag = (key ushr 3).toInt() // 声明只读变量 tag
            val wire = (key and 0x7L).toInt() // 声明只读变量 wire
            when { // 分支匹配
                tag == 1 && wire == 2 -> id = reader.readString() // 赋值 tag
                tag == 2 && wire == 2 -> title = reader.readString() // 赋值 tag
                tag == 3 && wire == 0 -> startTime = reader.readVarint() // 赋值 tag
                tag == 4 && wire == 0 -> endTime = reader.readVarint() // 赋值 tag
                tag == 5 && wire == 2 -> startLabel = reader.readString() // 赋值 tag
                tag == 6 && wire == 2 -> endLabel = reader.readString() // 赋值 tag
                else -> reader.skip(wire) // 否则分支
            } // 结束代码块
        } // 结束代码块

        if ( // 条件判断
            title.isBlank() || // 执行语句
            startTime <= 0L || // 执行语句
            endTime <= startTime // 执行语句
        ) { // 执行语句
            return null // 返回结果
        } // 结束代码块
        return EpgProgram( // 返回结果
            id = id, // 赋值 id
            title = title, // 赋值 title
            startTime = startTime, // 赋值 startTime
            endTime = endTime, // 赋值 endTime
            startLabel = startLabel, // 赋值 startLabel
            endLabel = endLabel, // 赋值 endLabel
        ) // 结束代码块
    } // 结束代码块

    private class ProtoReader(private val data: ByteArray) { // 定义类 ProtoReader
        private var position = 0 // 声明可变变量 position

        fun hasMore(): Boolean = position < data.size // 定义函数 hasMore

        fun readVarint(): Long { // 定义函数 readVarint
            var result = 0L // 声明可变变量 result
            var shift = 0 // 声明可变变量 shift
            while (shift < 64) { // 条件循环
                if (position >= data.size) error("节目单 protobuf 数据不完整") // 条件判断
                val byte = data[position++].toInt() and 0xFF // 声明只读变量 byte
                result = result or ((byte and 0x7F).toLong() shl shift) // 赋值 result
                if (byte and 0x80 == 0) return result // 条件判断
                shift += 7 // 执行语句
            } // 结束代码块
            error("节目单 protobuf varint 过长") // 调用 error
        } // 结束代码块

        fun readBytes(): ByteArray { // 定义函数 readBytes
            val length = readVarint() // 声明只读变量 length
            if (length < 0 || length > (data.size - position).toLong()) { // 条件判断
                error("节目单 protobuf 长度无效") // 调用 error
            } // 结束代码块
            val end = position + length.toInt() // 声明只读变量 end
            return data.copyOfRange(position, end).also { // 返回结果
                position = end // 赋值 position
            } // 结束代码块
        } // 结束代码块

        fun readString(): String = readBytes().toString(Charsets.UTF_8) // 定义函数 readString

        fun skip(wire: Int) { // 定义函数 skip
            when (wire) { // 分支匹配
                0 -> readVarint() // 执行语句
                1 -> advance(8) // 执行语句
                2 -> { // 执行语句
                    val length = readVarint() // 声明只读变量 length
                    if (length < 0 || length > (data.size - position).toLong()) { // 条件判断
                        error("节目单 protobuf 长度无效") // 调用 error
                    } // 结束代码块
                    advance(length.toInt()) // 调用 advance
                } // 结束代码块
                5 -> advance(4) // 执行语句
                else -> error("不支持的节目单 protobuf 字段类型：$wire") // 否则分支
            } // 结束代码块
        } // 结束代码块

        private fun advance(length: Int) { // 定义函数 advance
            if (length < 0 || length > data.size - position) { // 条件判断
                error("节目单 protobuf 跳转越界") // 调用 error
            } // 结束代码块
            position += length // 执行语句
        } // 结束代码块
    } // 结束代码块
} // 结束代码块
