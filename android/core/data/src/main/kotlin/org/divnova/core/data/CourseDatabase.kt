package org.divnova.core.data

import androidx.room.Dao
import androidx.room.Database
import androidx.room.Entity
import androidx.room.Index
import androidx.room.Insert
import androidx.room.PrimaryKey
import androidx.room.Query
import androidx.room.RoomDatabase
import androidx.room.Transaction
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
    /** 0: not identified, 1: likely, 2: sure. Null until the course has been analysed for it. */
    val subjectLevel: Int? = null,
    /** Subjects found in the text, best first, separated by commas. */
    val subjectSuggestions: String? = null,
    /** Words of the course behind the first suggestion, one per line. */
    val subjectWords: String? = null,
    /** Subject chosen by the learner. It always wins over the recognised one. */
    val chosenSubject: String? = null,
) {
    val suggestions: List<String> get() = subjectSuggestions.orEmpty().split(',').filter { it.isNotEmpty() }

    /** Subject to show and to use, or null when it is not identified. */
    val subject: String? get() = chosenSubject ?: suggestions.firstOrNull()?.takeIf { (subjectLevel ?: 0) > 0 }
}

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
    /** Notions the learner got wrong, one per line. Null in answers older than the progression. */
    val missed: String? = null,
    /** Name of the kind of exercise. */
    val kind: String? = null,
    /** From 1 to 4. */
    val difficulty: Int? = null,
    /** Whether it was asked to find out what was already known. */
    val diagnostic: Boolean? = null,
)

/**
 * Where the learner stands on one notion, so that every subject can be shown without
 * opening every course. Worked out again from the answers after each of them.
 */
@Entity(tableName = "skills", primaryKeys = ["courseId", "position"])
data class SkillEntity(
    val courseId: String,
    /** Place of the notion in the course. */
    val position: Int,
    val notion: String,
    /** 0 when never met, then the five levels. */
    val level: Int,
    val weak: Boolean,
    val nextReview: Long?,
)

/** Which kind of training an answer belongs to. The names are stored. */
enum class Area { MATH, TIME }

/** Answer to a calculation, or to an exercise about the order of events of a course. */
@Entity(tableName = "training", indices = [Index("area", "courseId")])
data class TrainingEntity(
    @PrimaryKey(autoGenerate = true) val id: Long = 0,
    val area: String,
    /** Empty for calculation, which needs no course. */
    val courseId: String,
    val exerciseId: String,
    /** Skills or events practised, one per line. */
    val skills: String,
    /** Those the learner got wrong, one per line. */
    val missed: String,
    /** Name of the kind of exercise. */
    val kind: String,
    /** From 1 to 4. */
    val difficulty: Int,
    val diagnostic: Boolean,
    val answeredAt: Long,
)

@Dao
interface TrainingDao {
    @Insert
    suspend fun insert(answer: TrainingEntity)

    @Query("SELECT * FROM training WHERE area = :area AND courseId = :courseId ORDER BY id")
    suspend fun of(area: String, courseId: String): List<TrainingEntity>

    @Query("SELECT * FROM training WHERE area = :area AND courseId = :courseId ORDER BY id")
    fun observe(area: String, courseId: String): Flow<List<TrainingEntity>>

    @Query("DELETE FROM training WHERE courseId = :courseId")
    suspend fun deleteOf(courseId: String)
}

@Dao
interface SkillDao {
    @Query("SELECT * FROM skills ORDER BY courseId, position")
    fun observeAll(): Flow<List<SkillEntity>>

    @Insert
    suspend fun insert(skills: List<SkillEntity>)

    @Query("DELETE FROM skills WHERE courseId = :courseId")
    suspend fun deleteOf(courseId: String)

    @Transaction
    suspend fun replace(courseId: String, skills: List<SkillEntity>) {
        deleteOf(courseId)
        insert(skills)
    }
}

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

    @Query("SELECT * FROM courses WHERE id = :id")
    fun observe(id: String): Flow<CourseEntity?>

    @Insert
    suspend fun insert(course: CourseEntity)

    @Query("UPDATE courses SET lastOpenedAt = :now WHERE id = :id")
    suspend fun markOpened(id: String, now: Long)

    @Query("UPDATE courses SET lastChapter = :chapter WHERE id = :id")
    suspend fun saveChapter(id: String, chapter: Int)

    @Query("UPDATE courses SET title = :title WHERE id = :id")
    suspend fun rename(id: String, title: String)

    @Query("UPDATE courses SET subjectLevel = :level, subjectSuggestions = :suggestions, subjectWords = :words WHERE id = :id")
    suspend fun saveSubject(id: String, level: Int, suggestions: String, words: String)

    @Query("UPDATE courses SET chosenSubject = :subject WHERE id = :id")
    suspend fun chooseSubject(id: String, subject: String?)

    @Query("DELETE FROM courses WHERE id = :id")
    suspend fun delete(id: String)
}

@Database(entities = [CourseEntity::class, AnswerEntity::class, SkillEntity::class, TrainingEntity::class], version = 5)
abstract class CourseDatabase : RoomDatabase() {
    abstract fun courses(): CourseDao

    abstract fun answers(): AnswerDao

    abstract fun skills(): SkillDao

    abstract fun training(): TrainingDao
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

/** Adds the subject of a course. It is recognised when an older course is opened again. */
internal val ADD_SUBJECT = object : Migration(2, 3) {
    override fun migrate(db: SupportSQLiteDatabase) {
        db.execSQL("ALTER TABLE `courses` ADD COLUMN `subjectLevel` INTEGER")
        for (column in listOf("subjectSuggestions", "subjectWords", "chosenSubject")) {
            db.execSQL("ALTER TABLE `courses` ADD COLUMN `$column` TEXT")
        }
    }
}

/** Adds what the progression needs. Older answers are kept and still count. */
internal val ADD_PROGRESS = object : Migration(3, 4) {
    override fun migrate(db: SupportSQLiteDatabase) {
        for (column in listOf("`missed` TEXT", "`kind` TEXT", "`difficulty` INTEGER", "`diagnostic` INTEGER")) {
            db.execSQL("ALTER TABLE `answers` ADD COLUMN $column")
        }
        db.execSQL(
            "CREATE TABLE IF NOT EXISTS `skills` (`courseId` TEXT NOT NULL, `position` INTEGER NOT NULL, " +
                "`notion` TEXT NOT NULL, `level` INTEGER NOT NULL, `weak` INTEGER NOT NULL, `nextReview` INTEGER, " +
                "PRIMARY KEY(`courseId`, `position`))",
        )
    }
}

/** Adds the answers to calculation and to chronology. Nothing else changes. */
internal val ADD_TRAINING = object : Migration(4, 5) {
    override fun migrate(db: SupportSQLiteDatabase) {
        db.execSQL(
            "CREATE TABLE IF NOT EXISTS `training` (`id` INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL, " +
                "`area` TEXT NOT NULL, `courseId` TEXT NOT NULL, `exerciseId` TEXT NOT NULL, `skills` TEXT NOT NULL, " +
                "`missed` TEXT NOT NULL, `kind` TEXT NOT NULL, `difficulty` INTEGER NOT NULL, " +
                "`diagnostic` INTEGER NOT NULL, `answeredAt` INTEGER NOT NULL)",
        )
        db.execSQL("CREATE INDEX IF NOT EXISTS `index_training_area_courseId` ON `training` (`area`, `courseId`)")
    }
}

internal val MIGRATIONS = arrayOf(ADD_ANSWERS, ADD_SUBJECT, ADD_PROGRESS, ADD_TRAINING)
