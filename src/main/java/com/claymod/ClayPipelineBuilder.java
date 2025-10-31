package com.claymod;

import com.mojang.blaze3d.pipeline.RenderPipeline;

public class ClayPipelineBuilder extends RenderPipeline.Builder {
    public ClayPipelineBuilder(RenderPipeline.Snippet... snippets) {
        for (RenderPipeline.Snippet snippet : snippets) {
            super.withSnippet(snippet);
        }
    }
}
