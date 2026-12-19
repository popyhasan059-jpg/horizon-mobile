package com.horizon.mobile

import android.app.Activity
import android.os.Bundle
import android.opengl.GLSurfaceView
import android.opengl.GLES20
import android.widget.Toast
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.nio.FloatBuffer
import java.nio.ShortBuffer
import javax.microedition.khronos.egl.EGLConfig
import javax.microedition.khronos.opengles.GL10
import android.opengl.Matrix

class MainActivity : Activity() {

    private lateinit var glView: GLSurfaceView

    companion object {
        init {
            System.loadLibrary("horizon_android")
        }

        @JvmStatic
        external fun nativeEngineStatus(): String
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        val engineMessage = try {
            nativeEngineStatus()
        } catch (error: UnsatisfiedLinkError) {
            "Rust engine library could not be loaded"
        }

        Toast.makeText(
            this,
            engineMessage,
            Toast.LENGTH_LONG
        ).show()

        glView = GLSurfaceView(this)
        glView.setEGLContextClientVersion(2)
        glView.setRenderer(HorizonRenderer())

        setContentView(glView)
    }

    override fun onPause() {
        super.onPause()
        glView.onPause()
    }

    override fun onResume() {
        super.onResume()
        glView.onResume()
    }
}

class HorizonRenderer : GLSurfaceView.Renderer {

    private var program = 0
    private var positionHandle = 0
    private var colorHandle = 0
    private var mvpHandle = 0

    private lateinit var vertexBuffer: FloatBuffer
    private lateinit var indexBuffer: ShortBuffer

    private val vertices = floatArrayOf(
        // Front
        -1f, -1f,  1f,
         1f, -1f,  1f,
         1f,  1f,  1f,
        -1f,  1f,  1f,

        // Back
        -1f, -1f, -1f,
         1f, -1f, -1f,
         1f,  1f, -1f,
        -1f,  1f, -1f
    )

    private val indices = shortArrayOf(
        0, 1, 2, 0, 2, 3,
        5, 4, 7, 5, 7, 6,
        4, 0, 3, 4, 3, 7,
        1, 5, 6, 1, 6, 2,
        3, 2, 6, 3, 6, 7,
        4, 5, 1, 4, 1, 0
    )

    private val faceColors = arrayOf(
        floatArrayOf(0.35f, 0.75f, 0.20f, 1f),
        floatArrayOf(0.30f, 0.20f, 0.10f, 1f),
        floatArrayOf(0.30f, 0.20f, 0.10f, 1f),
        floatArrayOf(0.30f, 0.20f, 0.10f, 1f),
        floatArrayOf(0.40f, 0.80f, 0.25f, 1f),
        floatArrayOf(0.30f, 0.20f, 0.10f, 1f)
    )

    private var rotation = 0f

    private val projection = FloatArray(16)
    private val view = FloatArray(16)
    private val model = FloatArray(16)
    private val mvp = FloatArray(16)
    private val temp = FloatArray(16)

    override fun onSurfaceCreated(
        gl: GL10?,
        config: EGLConfig?
    ) {
        GLES20.glClearColor(0.45f, 0.72f, 0.95f, 1f)
        GLES20.glEnable(GLES20.GL_DEPTH_TEST)

        vertexBuffer = ByteBuffer
            .allocateDirect(vertices.size * 4)
            .order(ByteOrder.nativeOrder())
            .asFloatBuffer()

        vertexBuffer.put(vertices)
        vertexBuffer.position(0)

        indexBuffer = ByteBuffer
            .allocateDirect(indices.size * 2)
            .order(ByteOrder.nativeOrder())
            .asShortBuffer()

        indexBuffer.put(indices)
        indexBuffer.position(0)

        val vertexShader = """
            uniform mat4 uMVP;
            attribute vec4 aPosition;

            void main() {
                gl_Position = uMVP * aPosition;
            }
        """

        val fragmentShader = """
            precision mediump float;
            uniform vec4 uColor;

            void main() {
                gl_FragColor = uColor;
            }
        """

        program = createProgram(vertexShader, fragmentShader)

        positionHandle =
            GLES20.glGetAttribLocation(program, "aPosition")

        colorHandle =
            GLES20.glGetUniformLocation(program, "uColor")

        mvpHandle =
            GLES20.glGetUniformLocation(program, "uMVP")
    }

    override fun onSurfaceChanged(
        gl: GL10?,
        width: Int,
        height: Int
    ) {
        GLES20.glViewport(0, 0, width, height)

        val ratio = width.toFloat() / height.coerceAtLeast(1)

        Matrix.perspectiveM(
            projection, 0,
            60f, ratio,
            0.1f, 100f
        )

        Matrix.setLookAtM(
            view, 0,
            0f, 0f, 5f,
            0f, 0f, 0f,
            0f, 1f, 0f
        )
    }

    override fun onDrawFrame(gl: GL10?) {
        GLES20.glClear(
            GLES20.GL_COLOR_BUFFER_BIT or
            GLES20.GL_DEPTH_BUFFER_BIT
        )

        GLES20.glUseProgram(program)

        Matrix.setIdentityM(model, 0)

        Matrix.rotateM(model, 0, rotation, 0f, 1f, 0f)
        Matrix.rotateM(model, 0, -20f, 1f, 0f, 0f)

        Matrix.multiplyMM(temp, 0, view, 0, model, 0)
        Matrix.multiplyMM(mvp, 0, projection, 0, temp, 0)

        GLES20.glUniformMatrix4fv(
            mvpHandle, 1, false, mvp, 0
        )

        vertexBuffer.position(0)

        GLES20.glEnableVertexAttribArray(positionHandle)

        GLES20.glVertexAttribPointer(
            positionHandle,
            3,
            GLES20.GL_FLOAT,
            false,
            0,
            vertexBuffer
        )

        for (face in 0 until 6) {
            val color = faceColors[face]

            GLES20.glUniform4fv(
                colorHandle, 1, color, 0
            )

            indexBuffer.position(face * 6)

            GLES20.glDrawElements(
                GLES20.GL_TRIANGLES,
                6,
                GLES20.GL_UNSIGNED_SHORT,
                indexBuffer
            )
        }

        GLES20.glDisableVertexAttribArray(positionHandle)

        rotation += 0.6f
    }

    private fun createProgram(
        vertexSource: String,
        fragmentSource: String
    ): Int {

        val vertex = compileShader(
            GLES20.GL_VERTEX_SHADER,
            vertexSource
        )

        val fragment = compileShader(
            GLES20.GL_FRAGMENT_SHADER,
            fragmentSource
        )

        val result = GLES20.glCreateProgram()

        GLES20.glAttachShader(result, vertex)
        GLES20.glAttachShader(result, fragment)
        GLES20.glLinkProgram(result)

        return result
    }

    private fun compileShader(
        type: Int,
        source: String
    ): Int {

        val shader = GLES20.glCreateShader(type)

        GLES20.glShaderSource(shader, source)
        GLES20.glCompileShader(shader)

        return shader
    }
}