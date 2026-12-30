package org.divnova.core.data

import androidx.room.Dao
import androidx.room.Database
import androidx.room.Entity
import androidx.room.Insert
import androidx.room.PrimaryKey
import androidx.room.Query
import androidx.room.RoomDatabase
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

    @Query("DELETE FROM courses WHERE id = :id")
    suspend fun delete(id: String)
}

@Database(entities = [CourseEntity::class], version = 1)
abstract class CourseDatabase : RoomDatabase() {
    abstract fun courses(): CourseDao
}
