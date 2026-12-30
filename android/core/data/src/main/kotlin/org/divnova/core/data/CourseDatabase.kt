package org.divnova.core.data

import androidx.room.Dao
import androidx.room.Database
import androidx.room.Entity
import androidx.room.Index
import androidx.room.Insert
import androidx.room.PrimaryKey
import androidx.room.Query
import androidx.room.RoomDatabase
import androidx.room.migration.Migration
import androidx.sqlite.db.SupportSQLiteDatabase
import kotlinx.coroutines.flow.Flow

/** Course of the library. The document itself is a private file named after [id]. */
@Entity(tableName = "courses")
data class CourseEntity(
    @PrimaryKey val id: String,
    val title: String,
    val isPdf: Boolean,
    val pageCount: Int,
    val paginated: Boolean,
    val importedAt: Long,
    val lastOpenedAt: Long? = null,
    /** Chapter opened last, to resume reading. */
    val lastChapter: Int? = null,
)

/** Answer given to an exercise. Stays on the phone and serves to choose the next exercises. */
@Entity(tableName = "answers", indices = [Index("courseId")])
data class AnswerEntity(
    @PrimaryKey(autoGenerate = true) val id: Long = 0,
    val courseId: String,
    val exerciseId: String,
    /** Notions practised, one per line. */
    val notions: String,
    val correct: Boolean,
    val answeredAt: Long,
)

@Dao
interface AnswerDao {
    @Insert
    suspend fun insert(answer: AnswerEntity)

    @Query("SELECT * FROM answers WHERE courseId = :courseId ORDER BY id")
    suspend fun of(courseId: String): List<AnswerEntity>

    @Query("DELETE FROM answers WHERE courseId = :courseId")
    suspend fun deleteOf(courseId: String)
}

@Dao
interface CourseDao {
    @Query("SELECT * FROM courses ORDER BY COALESCE(lastOpenedAt, importedAt) DESC")
    fun observeAll(): Flow<List<CourseEntity>>

    @Query("SELECT * FROM courses WHERE id = :id")
    suspend fun find(id: String): CourseEntity?

    @Insert
    suspend fun insert(course: CourseEntity)

    @Query("UPDATE courses SET lastOpenedAt = :now WHERE id = :id")
    suspend fun markOpened(id: String, now: Long)

    @Query("UPDATE courses SET lastChapter = :chapter WHERE id = :id")
    suspend fun saveChapter(id: String, chapter: Int)

    @Query("UPDATE courses SET title = :title WHERE id = :id")
    suspend fun rename(id: String, title: String)

    @Query("DELETE FROM courses WHERE id = :id")
    suspend fun delete(id: String)
}

@Database(entities = [CourseEntity::class, AnswerEntity::class], version = 2)
abstract class CourseDatabase : RoomDatabase() {
    abstract fun courses(): CourseDao

    abstract fun answers(): AnswerDao
}

/** Adds the answers. Courses imported with version 1 are kept. */
internal val ADD_ANSWERS = object : Migration(1, 2) {
    override fun migrate(db: SupportSQLiteDatabase) {
        db.execSQL(
            "CREATE TABLE IF NOT EXISTS `answers` (`id` INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL, " +
                "`courseId` TEXT NOT NULL, `exerciseId` TEXT NOT NULL, `notions` TEXT NOT NULL, " +
                "`correct` INTEGER NOT NULL, `answeredAt` INTEGER NOT NULL)",
        )
        db.execSQL("CREATE INDEX IF NOT EXISTS `index_answers_courseId` ON `answers` (`courseId`)")
    }
}
