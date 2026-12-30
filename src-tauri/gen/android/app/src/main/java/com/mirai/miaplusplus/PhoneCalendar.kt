package com.mirai.miaplusplus

import android.Manifest
import android.content.ContentProviderOperation
import android.content.ContentUris
import android.content.ContentValues
import android.content.Context
import android.content.pm.PackageManager
import android.net.Uri
import android.provider.CalendarContract
import android.provider.CalendarContract.Calendars
import android.provider.CalendarContract.Events
import android.provider.CalendarContract.Reminders
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.security.MessageDigest

/**
 * Classes, exams and deadlines in one of the phone's own calendars, which
 * Android syncs with its account. The page plans all of it
 * (src/lib/workspace/calendar) and the background check a part of it
 * (src-tauri/src/auth/background.rs).
 *
 * Every event ends its description with a mark made from the account and the
 * event's key. Only events with this account's mark are ever changed or
 * removed: a number alone may be the student's own event once the calendar's
 * storage was cleared. The mark is also what keeps a second phone, or MIA++
 * installed again, from adding everything twice.
 */
object PhoneCalendar {
  private const val ZONE = "Asia/Jakarta"
  private const val BATCH = 100
  private val lock = Any()

  /** Minutes before an event starts, at the moments MIA++ itself reminds
   *  (src/lib/workspace/notify/notify.ts): half an hour before a class, and
   *  an hour and a day before a deadline, whose event starts half an hour
   *  ahead of it. */
  private val CLASS_ALERTS = setOf(30)
  private val DEADLINE_ALERTS = setOf(30, 23 * 60 + 30)

  /** Kept out of backups: event numbers mean nothing on another phone. */
  private fun file(context: Context) = File(context.noBackupFilesDir, "calendar.json")

  private fun load(context: Context): JSONObject? = try {
    file(context).takeIf { it.exists() }?.let { JSONObject(it.readText()) }
  } catch (_: Exception) {
    null
  }

  private fun save(context: Context, saved: JSONObject) {
    val file = file(context)
    val next = File(file.parentFile, "${file.name}.tmp")
    next.writeText(saved.toString())
    if (!next.renameTo(file)) {
      file.delete()
      next.renameTo(file)
    }
  }

  private fun allowed(context: Context) =
    listOf(Manifest.permission.READ_CALENDAR, Manifest.permission.WRITE_CALENDAR).all {
      context.checkSelfPermission(it) == PackageManager.PERMISSION_GRANTED
    }

  private fun hash(text: String, length: Int) =
    MessageDigest.getInstance("SHA-256").digest(text.toByteArray())
      .joinToString("") { "%02x".format(it) }.take(length)

  private fun markOf(user: String) = "[MIA++ ${hash("user|${user.lowercase()}", 8)}-"
  private fun markOf(user: String, key: String) =
    "${markOf(user)}${hash("${user.lowercase()}|$key", 16)}]"

  private const val WRITABLE =
    "${Calendars.CALENDAR_ACCESS_LEVEL} >= ${Calendars.CAL_ACCESS_CONTRIBUTOR} AND " +
      "(${Calendars.SYNC_EVENTS} = 1 OR ${Calendars.ACCOUNT_TYPE} = '${CalendarContract.ACCOUNT_TYPE_LOCAL}')"

  /** The calendars that can be written to, Google's and each account's own
   *  first. */
  fun list(context: Context): JSONArray {
    class Found(val google: Boolean, val primary: Boolean, val json: JSONObject)
    val found = mutableListOf<Found>()
    context.contentResolver.query(
      Calendars.CONTENT_URI,
      arrayOf(
        Calendars._ID, Calendars.CALENDAR_DISPLAY_NAME, Calendars.ACCOUNT_NAME,
        Calendars.ACCOUNT_TYPE, Calendars.OWNER_ACCOUNT
      ),
      WRITABLE, null, null
    )?.use { row ->
      while (row.moveToNext()) {
        val account = row.getString(2).orEmpty()
        found += Found(
          row.getString(3) == "com.google",
          account.isNotEmpty() && account == row.getString(4),
          JSONObject()
            .put("id", row.getLong(0).toString())
            .put("name", row.getString(1)?.ifBlank { null } ?: account)
            .put("account", account)
        )
      }
    }
    return JSONArray(
      found.sortedWith(compareByDescending<Found> { it.google }.thenByDescending { it.primary })
        .map { it.json }
    )
  }

  private fun writable(context: Context, calendar: Long): Boolean =
    context.contentResolver.query(
      ContentUris.withAppendedId(Calendars.CONTENT_URI, calendar),
      arrayOf(Calendars._ID), WRITABLE, null, null
    )?.use { it.moveToFirst() } == true

  /** The account's marked events in the calendar, by mark. */
  private fun marked(context: Context, calendar: Long, user: String): Map<String, List<Pair<Long, Long>>> {
    val start = markOf(user)
    val found = mutableMapOf<String, MutableList<Pair<Long, Long>>>()
    context.contentResolver.query(
      Events.CONTENT_URI,
      arrayOf(Events._ID, Events.DTSTART, Events.DESCRIPTION),
      "${Events.CALENDAR_ID} = ? AND ${Events.DELETED} = 0 AND ${Events.DESCRIPTION} LIKE ?",
      arrayOf(calendar.toString(), "%$start%"), "${Events._ID} ASC"
    )?.use { row ->
      while (row.moveToNext()) {
        val text = row.getString(2)
        val from = text.lastIndexOf(start)
        val to = text.indexOf(']', from)
        if (to < 0) continue
        found.getOrPut(text.substring(from, to + 1)) { mutableListOf() } += row.getLong(0) to row.getLong(1)
      }
    } ?: throw IllegalStateException("The calendar did not answer.")
    return found
  }

  private fun event(id: Long): Uri = ContentUris.withAppendedId(Events.CONTENT_URI, id)

  private fun values(entry: JSONObject, mark: String) = ContentValues().apply {
    val note = entry.optString("note")
    put(Events.TITLE, entry.getString("title"))
    put(Events.DTSTART, entry.getLong("start"))
    put(Events.DTEND, entry.getLong("end"))
    put(Events.EVENT_TIMEZONE, ZONE)
    put(Events.EVENT_LOCATION, entry.optString("location"))
    put(Events.DESCRIPTION, if (note.isEmpty()) mark else "$note\n\n$mark")
    // A deadline does not keep the student busy.
    put(
      Events.AVAILABILITY,
      if (entry.getString("kind") == "deadline") Events.AVAILABILITY_FREE else Events.AVAILABILITY_BUSY
    )
  }

  private fun contentOf(entry: JSONObject) = hash(
    listOf("kind", "title", "start", "end", "location", "note").joinToString("\u0000") { entry.optString(it) },
    16
  )

  /** Replaces the alerts MIA++ put on an event, and none of the student's. */
  private fun alertChange(id: Long, old: Set<Int>, next: Set<Int>) = buildList {
    if (old.isNotEmpty()) {
      add(
        ContentProviderOperation.newDelete(Reminders.CONTENT_URI).withSelection(
          "${Reminders.EVENT_ID} = ? AND ${Reminders.METHOD} = ${Reminders.METHOD_ALERT} AND " +
            "${Reminders.MINUTES} IN (${old.joinToString()})",
          arrayOf(id.toString())
        ).build()
      )
    }
    for (minutes in next) {
      add(
        ContentProviderOperation.newInsert(Reminders.CONTENT_URI)
          .withValue(Reminders.EVENT_ID, id)
          .withValue(Reminders.METHOD, Reminders.METHOD_ALERT)
          .withValue(Reminders.MINUTES, minutes)
          .build()
      )
    }
  }

  /** Everything the page knows: "ok", "denied" or "gone". */
  fun sync(context: Context, calendar: Long, plan: JSONObject): String = synchronized(lock) {
    if (!allowed(context)) return "denied"
    if (!writable(context, calendar)) return "gone"
    val user = plan.getString("user")
    val saved = load(context)
    if (saved != null && (saved.optLong("calendar") != calendar || saved.optString("user") != user)) {
      empty(context, saved)
    }
    val current = load(context) ?: JSONObject()
      .put("calendar", calendar)
      .put("user", user)
      .put("entries", JSONObject())
      .put("declined", JSONObject())
    apply(context, current, plan, whole = true)
    "ok"
  }

  /** What a background check knows. Does nothing unless the student turned
   *  this on, for the account that was checked. */
  fun merge(context: Context, user: String, plan: JSONObject) {
    synchronized(lock) {
      val saved = load(context) ?: return
      if (saved.optString("user") != user || !allowed(context)) return
      if (!writable(context, saved.getLong("calendar"))) return
      apply(context, saved, plan, whole = false)
    }
  }

  /** Removes every event MIA++ added and forgets the calendar. */
  fun clear(context: Context) {
    synchronized(lock) { load(context)?.let { empty(context, it) } }
  }

  private fun empty(context: Context, saved: JSONObject) {
    val calendar = saved.getLong("calendar")
    if (allowed(context) && writable(context, calendar)) {
      val events = marked(context, calendar, saved.getString("user")).values.flatten()
      run(context, events.map { (id) -> ContentProviderOperation.newDelete(event(id)).build() })
    }
    file(context).delete()
  }

  private fun run(context: Context, operations: List<ContentProviderOperation>) =
    operations.chunked(BATCH).flatMap {
      context.contentResolver.applyBatch(CalendarContract.AUTHORITY, ArrayList(it)).toList()
    }

  private fun items(plan: JSONObject, name: String): List<JSONObject>? =
    plan.optJSONArray(name)?.let { list -> (0 until list.length()).map(list::getJSONObject) }

  /**
   * Brings the calendar in line with a plan. A part the plan leaves out, and
   * all that began before `from`, stays as it is.
   *
   * A background check (`whole` false) knows less than the app: it adds only
   * classes of timetable slots the app never saw, removes only classes whose
   * slot is gone, and leaves exams alone.
   */
  private fun apply(context: Context, saved: JSONObject, plan: JSONObject, whole: Boolean) {
    val calendar = saved.getLong("calendar")
    val user = saved.getString("user")
    val from = plan.getLong("from")
    val classes = items(plan, "classes")
    val deadlines = items(plan, "deadlines")
    val slots = plan.getJSONArray("slots").let { list -> (0 until list.length()).map(list::getString).toSet() }
    val known = saved.optJSONArray("slots")
      ?.let { list -> (0 until list.length()).map(list::getString).toSet() } ?: emptySet()
    val entries = saved.getJSONObject("entries")
    val declined = saved.getJSONObject("declined")
    val marks = marked(context, calendar, user)
    if (whole) saved.put("alerts", plan.optBoolean("alerts"))
    val alerting = saved.optBoolean("alerts")

    // An event that is missing was deleted by the student, or made their own
    // by taking its mark out, and is not added again.
    // When all of them are, the calendar itself was emptied, as when its
    // account is synced anew, and they are added again.
    val missing = mutableListOf<String>()
    var held = 0
    for (key in entries.keys().asSequence().toList()) {
      val entry = entries.getJSONObject(key)
      if (entry.getLong("start") < from) continue
      val same = marks[markOf(user, key)].orEmpty().map { it.first }
      when {
        entry.getLong("id") in same -> held++
        same.isNotEmpty() -> {
          entry.put("id", same.first()).put("content", "")
          held++
        }
        else -> missing += key
      }
    }
    for (key in missing) {
      if (held > 0 || missing.size == 1) declined.put(key, entries.getJSONObject(key).getLong("start"))
      entries.remove(key)
    }
    for (key in declined.keys().asSequence().toList()) if (declined.getLong(key) < from) declined.remove(key)

    val operations = mutableListOf<ContentProviderOperation>()
    /** The entries to note down once their operation went through. */
    val added = mutableMapOf<Int, Pair<String, JSONObject>>()
    val wanted = mutableSetOf<String>()
    /** The alerts each event has from MIA++, by key; the student may have
     *  changed them since, and only a change of the setting changes them. */
    val alerts = mutableMapOf<String, Set<Int>>()
    fun note(id: Long, entry: JSONObject) = JSONObject()
      .put("id", id)
      .put("kind", entry.getString("kind"))
      .put("slot", entry.optString("slot"))
      .put("start", entry.getLong("start"))
      .put("content", contentOf(entry))

    for (entry in classes.orEmpty() + deadlines.orEmpty()) {
      val key = entry.getString("key")
      if (!wanted.add(key) || declined.has(key)) continue
      val alert = when {
        !alerting -> emptySet()
        entry.getString("kind") == "deadline" -> DEADLINE_ALERTS
        else -> CLASS_ALERTS
      }
      val mark = markOf(user, key)
      val old = entries.optJSONObject(key)
      if (!whole && old != null && old.getString("kind") != entry.getString("kind")) continue
      val same = marks[mark].orEmpty().map { it.first }
      val id = old?.getLong("id")?.takeIf { it in same } ?: same.firstOrNull()
      if (id == null) {
        if (!whole && entry.getString("kind") == "class" && entry.optString("slot") in known) continue
        added[operations.size] = key to entry
        alerts[key] = alert
        operations += ContentProviderOperation.newInsert(Events.CONTENT_URI)
          .withValues(values(entry, mark).apply { put(Events.CALENDAR_ID, calendar) })
          .build()
      } else if (id != old?.getLong("id") || old.getString("content") != contentOf(entry)) {
        operations += ContentProviderOperation.newUpdate(event(id)).withValues(values(entry, mark)).build()
        // One found by its mark alone may have any of them.
        val had = if (old == null) JSONArray(CLASS_ALERTS + DEADLINE_ALERTS) else old.optJSONArray("alerts")
        entries.put(key, note(id, entry).put("alerts", had))
      }
      if (id != null) alerts[key] = alert
    }

    for (key in entries.keys().asSequence().toList()) {
      val entry = entries.getJSONObject(key)
      if (key in wanted || entry.getLong("start") < from) continue
      val over = when (entry.getString("kind")) {
        "deadline" -> deadlines != null
        "class" -> classes != null && (whole || entry.getString("slot") !in slots)
        else -> classes != null && whole
      }
      if (!over) continue
      operations += ContentProviderOperation.newDelete(event(entry.getLong("id"))).build()
      entries.remove(key)
    }

    // Marked events that are not in the list: the same one twice, or left by
    // an earlier install.
    val ours = entries.keys().asSequence().map { entries.getJSONObject(it).getLong("id") }.toMutableSet()
    val gone = operations.filter { it.isDelete }.map { ContentUris.parseId(it.uri) }.toSet()
    val expected = wanted.associateBy { markOf(user, it) }
    for ((mark, events) in marks) {
      val key = expected[mark]
      val spare = if (key != null && events.any { it.first in ours }) events.filter { it.first !in ours }
      else if (key == null && whole && classes != null && deadlines != null) {
        events.filter { it.first !in ours && it.second >= from }
      } else emptyList()
      for ((id) in spare) if (id !in gone) operations += ContentProviderOperation.newDelete(event(id)).build()
    }

    // Noted down once the calendar has changed. After a stop halfway the next
    // plan does the rest again and finds what was added by its mark.
    if (whole && classes != null) saved.put("slots", JSONArray(slots))
    val results = run(context, operations)
    for ((index, item) in added) {
      val id = results.getOrNull(index)?.uri?.let(ContentUris::parseId) ?: continue
      entries.put(item.first, note(id, item.second))
    }
    // Only now is the number of a new event known.
    val changes = alerts.flatMap { (key, next) ->
      val entry = entries.optJSONObject(key) ?: return@flatMap emptyList()
      val old = entry.optJSONArray("alerts")
        ?.let { list -> (0 until list.length()).map(list::getInt).toSet() } ?: emptySet()
      if (old == next) return@flatMap emptyList()
      entry.put("alerts", JSONArray(next))
      alertChange(entry.getLong("id"), old, next)
    }
    run(context, changes)
    save(context, saved)
  }
}
